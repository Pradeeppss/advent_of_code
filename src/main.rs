use std::error::Error;


mod day1;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let result = day1::day_one().await;

    Ok(())
}
