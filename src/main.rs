use crate::data::Component;
use crate::storage::read_components;
use nalgebra::{DMatrix, DVector};

pub mod data;
mod storage;

fn count_nodes(component_list: &[Component]) -> u8 {
    let mut highest_node: u8 = 0;

    for component in component_list {
        let component_node_1: u8 = component.nodes[0];
        let component_node_2: u8 = component.nodes[1];

        if component_node_1 > highest_node {
            highest_node = component_node_1;
        }
        if component_node_2 > highest_node {
            highest_node = component_node_2;
        }
    }

    highest_node
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let component_list = read_components()?;

    let highest_node = count_nodes(&component_list) as usize;

    let mut resistances = DMatrix::from_element(highest_node, highest_node, 0.0);
    let mut currents = DVector::from_element(highest_node, 0.0);

    for component in &component_list {
        if component.c_type == 'R' {
            let g = 1.0 / component.value;

            let node_i = component.nodes[0];
            let node_j = component.nodes[1];

            if node_i == 0 {
                let row = node_j as usize;
                let col = node_j as usize;

                resistances[(row - 1, col - 1)] += g;
            } else if node_j == 0 {
                let row = node_i as usize;
                let col = node_i as usize;

                resistances[(row - 1, col - 1)] += g;
            } else {
                let row_1 = node_i as usize;
                let col_1 = node_i as usize;

                resistances[(row_1 - 1, col_1 - 1)] += g;

                let row_2 = node_i as usize;
                let col_2 = node_j as usize;

                resistances[(row_2 - 1, col_2 - 1)] += g * -1.0;

                let row_3 = node_j as usize;
                let col_3 = node_i as usize;

                resistances[(row_3 - 1, col_3 - 1)] += g * -1.0;

                let row_4 = node_j as usize;
                let col_4 = node_j as usize;

                resistances[(row_4 - 1, col_4 - 1)] += g;
            }
        } else if component.c_type == 'I' {
            let node_i = component.nodes[0];
            let node_j = component.nodes[1];

            if node_i == 0 {
                let row = node_j as usize;
                currents[row - 1] += component.value;
            } else if node_j == 0 {
                let row = node_i as usize;
                currents[row - 1] += component.value;
            } else {
                let row_1 = node_i as usize;
                currents[row_1 - 1] += component.value;

                let row_2 = node_j as usize;
                currents[row_2 - 1] += component.value * -1.0;
            }
        }
    }

    print!("{}", resistances);
    print!("{}", currents);

    let lu = resistances.lu();
    let x = lu.solve(&currents).expect("Szingularis matrix!");

    print!("{}", x);

    Ok(())
}
