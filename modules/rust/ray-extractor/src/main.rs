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
    let costs = cost(Plan::SeqScan);
    let reltuples: f64 = 683178.0;
    let cpu_tuples_cost: f64 = 0.01;
    let ssdc = seq_scan_disk_cost(relpages, seq_page_cost);
    let cc = cpu_costs(reltuples, cpu_tuples_cost);
    let ph_costs = cc + ssdc;
    println!(
        "Planner costs {} and seq cost {}
cpu costs {}  all phys costs are {}\n",
        costs, ssdc, cc, ph_costs
    );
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
    let theirs = plan.total_cost;
    println!("type:  {}, total cost: {}", plan.plan_type, theirs);
    assert!(
        (ours - plan.total_cost).abs() < 1e-6,
        "ours={ours}, theirs={theirs}"
    );
    Ok(())
}

async fn seq_scan_with_where(client: &Client) -> Result<(), Box<dyn Error>> {
    let plan = explain_plan_cost(
        &client,
        "SELECT * FROM postgres_air.flight WHERE departure_airport = 'JFK'",
        "postgres_air",
        "flight",
    )
    .await?;
    let theirs = plan.total_cost;
    println!("type: {}, total cost: {}", plan.plan_type, theirs);
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let client = connect_database().await?;

    seq_scan_exp_001(&client).await?;
    seq_scan_with_where(&client).await?;
    Ok(())
}
