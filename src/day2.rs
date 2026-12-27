use std::{collections::HashMap, fs};


pub async fn day_two() {
    let path = "src/data/day_2.txt";
    let content = fs::read_to_string(path).expect("failed to read file");

    
    let result_one = distance_moved(&content);

    let content_rearranged = rearrange_content(content);
    let result_two = distance_moved(&content_rearranged);
    println!("day_2 task 1: {result_one}");
    println!("day_2 task 2: {result_two}");
}

fn rearrange_content(content: String) -> String {
    let mut output = String::new();
    let mut map= HashMap::from([
        ('r', 0),
        ('o', 0), 
        ('y', 0), 
        ('g', 0), 
        ('b', 0), 
        ('v', 0),
    ]);
    for c in content.chars() {
        map.entry(c).and_modify(|v| *v += 1).or_insert(0);
    }
    for i in ['r', 'v', 'b', 'g', 'y', 'o'] {
        if let Some(num) = map.get(&i) {
            let s = i.to_string().repeat(*num);
            let whole = format!("{}{}", output, s);
            output = whole;
        }
    }
    output
}

fn distance_moved(content: &String) -> i32 {
    let pattern = HashMap::from([
        ("r", 0),
        ("o", 1), 
        ("y", 2), 
        ("g", 3), 
        ("b", 4), 
        ("v", 5),
    ]);
    let mut pos = 0;
    let mut curr = 0;
    let mut next; 
    for c in content.chars() {
        let c_str = c.to_string();
        if let Some(ind) = pattern.get(c_str.as_str()) {
            next = *ind;
            if next > curr {
                pos += next - curr;
                curr = next;
            }else {
                pos += 6 - curr + next;
                curr = next;
            }
        }
    }
    pos
}