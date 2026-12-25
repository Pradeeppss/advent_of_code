use std::{collections::HashMap, fs};

use reqwest::Error;


pub async fn day_one(){
    let path = "src/data/day_1.txt";
    let content = fs::read_to_string(path).expect("failed to read file");
    let mut id_count = HashMap::new();
    for id in  content.split("\n") {
        match id.parse::<i32>() {
            Ok(n) => {
                if let Some(curr) = id_count.get(&n) {
                    let count = curr + 1;
                    id_count.insert(n, count);
                } else {
                    id_count.insert(n, 1);
                } 
            },
            Err(e) => continue
        };
        // println!("{id}, and");
    };
    // println!("{:?}", id_count);
    let mut winners = [0,0,0];
    let mut losers = [0,0,0];
    for i in 0..3 {
        let mut largest = 0;
        let mut lowest = 100;
        id_count.iter_mut().for_each(|(key, value)| {
            if *value > largest {
                largest = *value;
                winners[i] = *key;
            }
            if *value < lowest {
                lowest = *value;
                losers[i] = *key;
            }
        });
        id_count.remove(&winners[i]);
        id_count.remove(&losers[i]);
    }
    println!("{}", winners[0] * winners[1] * winners[2]);
    println!("{:?}", losers);
    println!("{}", losers[0] * losers[1] * losers[2]);
}