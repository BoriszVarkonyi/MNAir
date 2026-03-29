use std::fs::File;
use std::io::{BufWriter, Write};
use std::time::Duration;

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

fn stamp_matrix(matrix: &mut DMatrix<f64>, nodes: [u8; 2], value: f64) {
    let node_i = nodes[0];
    let node_j = nodes[1];

    if node_i == 0 {
        let row = node_j as usize;
        let col = node_j as usize;

        matrix[(row - 1, col - 1)] += value;
    } else if node_j == 0 {
        let row = node_i as usize;
        let col = node_i as usize;

        matrix[(row - 1, col - 1)] += value;
    } else {
        let row_1 = node_i as usize;
        let col_1 = node_i as usize;

        matrix[(row_1 - 1, col_1 - 1)] += value;

        let row_2 = node_i as usize;
        let col_2 = node_j as usize;

        matrix[(row_2 - 1, col_2 - 1)] += value * -1.0;

        let row_3 = node_j as usize;
        let col_3 = node_i as usize;

        matrix[(row_3 - 1, col_3 - 1)] += value * -1.0;

        let row_4 = node_j as usize;
        let col_4 = node_j as usize;

        matrix[(row_4 - 1, col_4 - 1)] += value;
    }
}

fn format_simulation_line(total_seconds: f64, node_values: &DVector<f64>) -> String {
    let duration = Duration::from_secs_f64(total_seconds.max(0.0));
    let total_whole_seconds = duration.as_secs();
    let minutes = total_whole_seconds / 60;
    let seconds = total_whole_seconds % 60;
    let tenths = duration.subsec_millis() / 100;

    let nodes = node_values
        .iter()
        .enumerate()
        .map(|(index, value)| format!("N{}:{}", index + 1, value))
        .collect::<Vec<_>>()
        .join(", ");

    format!("{minutes:02}:{seconds:02}:{tenths} : {nodes}")
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let component_list = read_components().expect("failed to read components");

    let highest_node = count_nodes(&component_list) as usize;

    let mut resistances = DMatrix::from_element(highest_node, highest_node, 0.0);
    let mut capacitors = DMatrix::from_element(highest_node, highest_node, 0.0);
    let mut currents = DVector::from_element(highest_node, 0.0);

    for component in &component_list {
        if component.c_type == 'R' {
            let g = 1.0 / component.value;
            stamp_matrix(&mut resistances, component.nodes, g);
        } else if component.c_type == 'C' {
            stamp_matrix(&mut capacitors, component.nodes, component.value);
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

    debug_assert_eq!(capacitors.shape(), resistances.shape());

    print!("{}", resistances);
    print!("{}", currents);
    print!("{}", capacitors);

    let dt = 0.01;
    let g_prime = &resistances + (&capacitors * (1.0 / dt));
    let lu = g_prime.lu();

    let mut x = DVector::from_element(highest_node, 0.0);
    let output_file = File::create("simulation_output.txt")?;
    let mut output_writer = BufWriter::new(output_file);

    for step in 0..10000 {
        let b_prime = &currents + (&capacitors * (1.0 / dt)) * &x;

        x = lu.solve(&b_prime).expect("Szingularis matrix!");

        writeln!(
            output_writer,
            "{}",
            format_simulation_line(step as f64 * dt, &x)
        )?;
    }

    output_writer.flush()?;

    Ok(())
}
