use std::collections::HashMap;
use std::collections::HashSet;
use nalgebra::{DMatrix, DVector};



fn main() {
    // read and parse input
    let input: String = read_file(&"../input.txt".to_string());
    let (eqns, all_vars) = create_eqns(input);
    let mut var_hash: HashMap<String, usize> = HashMap::new();
    for (index, var) in all_vars.iter().enumerate() {
        var_hash.insert(var.clone(), index);
    }
    // create the variable matrix
    let mut matrix: Vec<Vec<f32>> = Vec::new();
    let rows = eqns.len();
    let cols = var_hash.len();
    let mut soln_vector: Vec<f32> = Vec::new();
    for eqn in eqns {
        let mut row: Vec<f32> = vec![0.0; cols];
        for (var, num) in eqn {
            if var == "v" {
                soln_vector.push(num);
                continue;
            }
            let index = *var_hash.get(&var).unwrap();
            row[index] = num;
        }
        matrix.push(row);
    }
    let flat: Vec<f64> = matrix.iter().flatten().map(|&v| v as f64).collect();
    let a = DMatrix::from_row_slice(rows, cols, &flat);
    let b = DVector::from_vec(soln_vector.iter().map(|&v| v as f64).collect());
    let x = a.clone().svd(true, true).solve(&b, 1e-10).unwrap();
    
    // return of interst
    let goal1: String = "X_x".to_string();
    let goal2: String = "X_y".to_string();
    let index = *var_hash.get(&goal1).unwrap();
    let val = x[index];
    let index2 = *var_hash.get(&goal2).unwrap();
    let val2 = x[index2];
    println!("{val} {val2}");
}

fn create_eqns(input: String) -> (Vec<HashMap<String, f32>>, HashSet<String>) {
    let mut eqns: Vec<HashMap<String, f32>> = Vec::new();
    let mut all_vars: HashSet<String> = HashSet::new();
    for line in input.lines().map(|x| x.to_string()) {
        let split: Vec<String> = line.split(" ").map(|x| x.to_string()).collect();
        let mut eqn1: HashMap<String, f32> = HashMap::new();
        let mut eqn2: HashMap<String, f32> = HashMap::new();
        // if hard set location
        if split[2].eq("at") {
            let loc: Vec<f32> = split[3].split(",").map(|x| x.parse().unwrap()).collect();
            let name = format!("{}_x", split[0]);
            all_vars.insert(name.clone());
            eqn1.insert(name, 1.0);
            eqn1.insert("v".to_string(), loc[0]);
            let name = format!("{}_y", split[0]);
            all_vars.insert(name.clone());
            eqn2.insert(name, 1.0);
            eqn2.insert("v".to_string(), loc[1]);

        } else if split[3].eq("from") {
            let loc: Vec<f32> = split[2].split(",").map(|x| x.parse().unwrap()).collect();
            let name = format!("{}_x", split[0]);
            let base = format!("{}_x", split[4]);
            all_vars.insert(name.clone());
            all_vars.insert(base.clone());
            eqn1.insert(name, 1.0);
            eqn1.insert(base, -1.0);
            eqn1.insert("v".to_string(), loc[0]);
            let name = format!("{}_y", split[0]);
            let base = format!("{}_y", split[4]);
            all_vars.insert(name.clone());
            all_vars.insert(base.clone());
            eqn2.insert(name, 1.0);
            eqn2.insert(base, -1.0);
            eqn2.insert("v".to_string(), loc[1]);
        } else {
            let name = format!("{}_x", split[0]);
            let base1: String = format!("{}_x", split[3]);
            let base2: String = format!("{}_x", split[5]);
            all_vars.insert(name.clone());
            all_vars.insert(base1.clone());
            all_vars.insert(base2.clone());
            eqn1.insert(name, 1.0);
            eqn1.insert(base1, -0.5);
            eqn1.insert(base2, -0.5);
            eqn1.insert("v".to_string(), 0.0);
            let name = format!("{}_y", split[0]);
            let base1: String = format!("{}_y", split[3]);
            let base2: String = format!("{}_y", split[5]);
            all_vars.insert(name.clone());
            all_vars.insert(base1.clone());
            all_vars.insert(base2.clone());
            eqn2.insert(name, 1.0);
            eqn2.insert(base1, -0.5);
            eqn2.insert(base2, -0.5);
            eqn2.insert("v".to_string(), 0.0);
        }
        eqns.push(eqn1);
        eqns.push(eqn2);
    }
    (eqns, all_vars)
}



fn read_file(path: &String) -> String {
    std::fs::read_to_string(path).unwrap()
}
