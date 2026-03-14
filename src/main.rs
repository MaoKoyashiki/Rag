use qdrant_client::Qdrant;
use qdrant_client::qdrant::Distance;
use qdrant_client::qdrant::{CreateCollectionBuilder, VectorParamsBuilder};
use qdrant_client::qdrant::{PointStruct, UpsertPointsBuilder};
use qdrant_client::qdrant::QueryPointsBuilder;
use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()>{
    // Initialize the client
    let client = Qdrant::from_url("http://localhost:6334").build()?;

    // Create a collection
    client
        .create_collection(
        CreateCollectionBuilder::new("test_collection")
            .vectors_config(VectorParamsBuilder::new(4, Distance::Dot)),
    )
    .await?;

    // Add vectors
    let points = vec![
        PointStruct::new(1, vec![0.05, 0.61, 0.76, 0.74], [("city", "Berlin".into())]),
        PointStruct::new(2, vec![0.19, 0.81, 0.75, 0.11], [("city", "London".into())]),
        PointStruct::new(3, vec![0.36, 0.55, 0.47, 0.94], [("city", "Moscow".into())]),
    ];
    
    let response = client
        .upsert_points(UpsertPointsBuilder::new("test_collection", points).wait(true))
        .await?;
    
    dbg!(response);
    Ok(())
}
