use std::fs::File;
use std::io::prelude::*;

use crate::data::Component;

pub fn read_components() -> Result<Vec<Component>, Box<dyn std::error::Error>> {
    let mut file = File::open("src/ex/example.json")?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;

    let components: Vec<Component> = serde_json::from_str(&contents)?;

    //println!("{:?}", components);

    Ok(components)
}
