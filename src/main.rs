use std::error::Error;


mod day1;
mod day2;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    day1::day_one().await;
    day2::day_two().await;

    Ok(())
}
