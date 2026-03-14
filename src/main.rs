use qdrant_client::Qdrant;
use qdrant_client::qdrant::Distance;
use qdrant_client::qdrant::{Condition, Filter, QueryPointsBuilder};
use qdrant_client::qdrant::{CreateCollectionBuilder, VectorParamsBuilder};
use qdrant_client::qdrant::{PointStruct, UpsertPointsBuilder};
use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()>{
    // Initialize the client
    let client = Qdrant::from_url("http://localhost:6334").build()?;

    // Run a query
    let search_result = client
    .query(
        QueryPointsBuilder::new("test_collection")
            .query(vec![0.2, 0.1, 0.9, 0.7])
    )
    .await?;

    dbg!(search_result);   

    let search_result = client
    .query(
        QueryPointsBuilder::new("test_collection")
            .query(vec![0.2, 0.1, 0.9, 0.7])
            .filter(Filter::must([Condition::matches(
                "city",
                "London".to_string(),
            )]))
            .with_payload(true),
    )
    .await?;

    dbg!(search_result);
    Ok(())
}
