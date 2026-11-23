use ray_extractor::execute_cmd;
use ray_extractor::explain_plan_cost;
use std::error::Error;
use tokio_postgres::{Client, NoTls};

pub async fn connect_database() -> Result<Client, Box<dyn Error>> {
    let database_url = std::env::var("DATABASE_URL")?;

    let (client, connection) = tokio_postgres::connect(&database_url, NoTls).await?;

    tokio::spawn(async move {
        if let Err(error) = connection.await {
            eprintln!("PostgreSQL connection error: {error}");
        }
    });

    Ok(client)
}

enum Plan {
    SeqScan,
}
fn cost(_p: Plan) -> f64 {
    42.0
}
fn seq_scan_disk_cost(relpages: f64, seq_page_cost: f64) -> f64 {
    relpages * seq_page_cost
}

fn cpu_costs(reltuples: f64, cpu_tuples_cost: f64) -> f64 {
    reltuples * cpu_tuples_cost
}

fn seq_scan_cost() -> f64 {
    let relpages: f64 = 8608.0;
    let seq_page_cost: f64 = 1.0;
    let _costs = cost(Plan::SeqScan);
    let reltuples: f64 = 683178.0;
    let cpu_tuples_cost: f64 = 0.01;
    let ssdc = seq_scan_disk_cost(relpages, seq_page_cost);
    let cc = cpu_costs(reltuples, cpu_tuples_cost);
    let ph_costs = cc + ssdc;
    return ph_costs;
}

async fn seq_scan_exp_001(client: &Client) -> Result<(), Box<dyn Error>> {
    let ours = seq_scan_cost();

    let plan = explain_plan_cost(
        &client,
        "SELECT * FROM postgres_air.flight",
        "postgres_air",
        "flight",
    )
    .await?;
    let theirs = plan.plan_type.total_cost;
    println!("\n=== Experiment 1: full table scan, no predicate, no index ===");
    println!("PostgreSQL selected plan: {}", plan.plan_type.node_type);
    println!("Our Seq Scan estimate: {ours:.6}");
    println!(
        "PostgreSQL estimated total cost: {theirs:.2}\nDifference: {:.6}",
        (ours - theirs).abs()
    );
    assert!(
        (ours - plan.plan_type.total_cost).abs() < 1e-6,
        "ours={ours}, theirs={theirs}"
    );
    Ok(())
}

async fn query_with_where(client: &Client, experiment: u8) -> Result<(), Box<dyn Error>> {
    let seq_scan_estimate = seq_scan_cost();
    let plan = explain_plan_cost(
        &client,
        "SELECT * FROM postgres_air.flight WHERE departure_airport = 'JFK'",
        "postgres_air",
        "flight",
    )
    .await?;
    let theirs = plan.plan_type.total_cost;
    let seq_scan_with_predicate = seq_scan_estimate + plan.reltuples * plan.cpu_operator_cost;

    println!("\n=== Experiment {experiment}: predicate departure_airport = 'JFK' ===");
    println!("PostgreSQL selected plan: {}", plan.plan_type.node_type);
    if let Some(child) = plan.plan_type.plans.first() {
        println!("PostgreSQL child plan: {}", child.node_type);
    }
    println!("\n reltuples {} relpages {}", plan.reltuples, plan.relpages);

    if plan.plan_type.node_type == "Seq Scan" {
        println!("Our Seq Scan estimate: {seq_scan_with_predicate:.6}");
        println!(
            "Difference: {:.6}",
            (seq_scan_with_predicate - theirs).abs()
        );
    } else {
        println!("Our {} estimate: not implemented", plan.plan_type.node_type);
        println!("Our Seq Scan reference: {seq_scan_with_predicate:.6}");
    }
    println!("PostgreSQL estimated total cost: {theirs:.2}");
    // assert!(
    //     (ours + plan.reltuples * plan.cpu_operator_cost - theirs).abs() < 0.01,
    //     "don't match"
    // );
    Ok(())
}

async fn create_index(client: &Client) -> Result<(), Box<dyn Error>> {
    execute_cmd(
        &client,
        "CREATE INDEX IF NOT EXISTS flight_departure_airport_idx
ON postgres_air.flight(departure_airport);",
    )
    .await?;
    println!("Index created");
    Ok(())
}

async fn drop_index(client: &Client) -> Result<(), Box<dyn Error>> {
    execute_cmd(
        &client,
        " DROP INDEX if exists postgres_air.flight_departure_airport_idx",
    )
    .await?;
    println!("Index deleted");
    Ok(())
}

async fn unset_parallel(client: &Client) -> Result<(), Box<dyn Error>> {
    execute_cmd(&client, " SET max_parallel_workers_per_gather = 0").await?;
    println!("parallel set to 0");
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let client = connect_database().await?;
    unset_parallel(&client).await?;
    drop_index(&client).await?;
    seq_scan_exp_001(&client).await?;
    query_with_where(&client, 2).await?;
    create_index(&client).await?;
    query_with_where(&client, 3).await?;
    drop_index(&client).await?;
    Ok(())
}
