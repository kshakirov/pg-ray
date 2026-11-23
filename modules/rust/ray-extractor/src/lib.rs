use std::error::Error;
use std::fmt::{Display, Formatter};

use serde::Deserialize;
use serde_json::Value;
use tokio_postgres::Client;
#[derive(Debug, Clone, PartialEq)]
pub struct PlanCost {
    pub plan_type: PlanType,
    pub relpages: f64,
    pub reltuples: f64,
    pub seq_page_cost: f64,
    pub cpu_tuple_cost: f64,
    pub cpu_operator_cost: f64,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct PlanType {
    #[serde(rename = "Node Type")]
    pub node_type: String,
    #[serde(rename = "Startup Cost")]
    pub startup_cost: f64,
    #[serde(rename = "Total Cost")]
    pub total_cost: f64,
    #[serde(rename = "Plan Rows")]
    pub plan_rows: i64,
    #[serde(rename = "Plan Width")]
    pub plan_width: i64,
    #[serde(rename = "Relation Name")]
    pub relation_name: Option<String>,
    #[serde(rename = "Index Name")]
    pub index_name: Option<String>,
    #[serde(rename = "Index Cond")]
    pub index_cond: Option<String>,
    #[serde(rename = "Recheck Cond")]
    pub recheck_cond: Option<String>,
    #[serde(rename = "Plans", default)]
    pub plans: Vec<PlanType>,
}
#[derive(Debug)]
pub enum ExplainPlanError {
    Database(tokio_postgres::Error),
    MissingField(&'static str),
}

impl Display for ExplainPlanError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Database(error) => write!(formatter, "PostgreSQL error: {error}"),
            Self::MissingField(field) => write!(formatter, "EXPLAIN JSON has no {field}"),
        }
    }
}

impl Error for ExplainPlanError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Database(error) => Some(error),
            Self::MissingField(_) => None,
        }
    }
}

impl From<tokio_postgres::Error> for ExplainPlanError {
    fn from(error: tokio_postgres::Error) -> Self {
        Self::Database(error)
    }
}

/// Returns the root plan node and PostgreSQL's estimated startup and total costs.
///
/// `sql` is sent to PostgreSQL as SQL text and must come from a trusted source.
/// The query is planned but not executed because `ANALYZE` is not requested.
pub async fn execute_cmd(client: &Client, sql: &str) -> Result<(), tokio_postgres::Error> {
    client.execute(sql, &[]).await?;
    Ok(())
}

pub async fn explain_plan_cost(
    client: &Client,
    sql: &str,
    schema: &str,
    table: &str,
) -> Result<PlanCost, Box<dyn Error>> {
    let statement = format!("EXPLAIN (FORMAT JSON) {sql}");
    let row = client.query_one(&statement, &[]).await?;
    let document: Value = row.try_get(0)?;

    let plan = document
        .get(0)
        .and_then(|root| root.get("Plan"))
        .ok_or(ExplainPlanError::MissingField("Plan"))?;
    let pt = PlanType::deserialize(plan)?;

    let planner_inputs = client
        .query_one(
            "
            SELECT
                c.relpages::double precision AS relpages,
                c.reltuples::double precision AS reltuples,
                current_setting('seq_page_cost')::double precision AS seq_page_cost,
                current_setting('cpu_tuple_cost')::double precision AS cpu_tuple_cost,
                current_setting('cpu_operator_cost')::double precision AS cpu_operator_cost
            FROM pg_catalog.pg_class AS c
            JOIN pg_catalog.pg_namespace AS n ON n.oid = c.relnamespace
            WHERE n.nspname = $1
              AND c.relname = $2
            ",
            &[&schema, &table],
        )
        .await?;

    Ok(PlanCost {
        plan_type: pt,
        relpages: planner_inputs.try_get("relpages")?,
        reltuples: planner_inputs.try_get("reltuples")?,
        seq_page_cost: planner_inputs.try_get("seq_page_cost")?,
        cpu_tuple_cost: planner_inputs.try_get("cpu_tuple_cost")?,
        cpu_operator_cost: planner_inputs.try_get("cpu_operator_cost")?,
    })
}
