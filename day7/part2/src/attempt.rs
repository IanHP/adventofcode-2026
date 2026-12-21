use std::collections::HashMap;
use std::collections::HashSet;


fn main() {
    // read and parse input
    let input: String = read_file(&"../input.txt".to_string());
    // create direction hash map
    let mut dir_hash: HashMap<String, Vec<Calculation>> = HashMap::new();
    for line in input.lines().map(|x| x.to_string()) {
        dir_hash = adv_parse_line(&line, dir_hash);
    }
    println!("{dir_hash:?}");
    // create stack and value_hash
    let mut value_hash: HashMap<String, [isize;2]> = HashMap::new();
    let mut dir_stack: Vec<String> = Vec::new();
    let mut line_set: HashMap<String, usize> = HashMap::new();
    let mut cant_solve_with: HashMap<String, HashSet<String>> = HashMap::new();
    // start the search
    let search: String = String::from("X");
    dir_stack.push(search.clone());
    'main: while dir_stack.len() > 0 {
        // get info abt top of stack
        let top: String = dir_stack.last().unwrap().clone();
        //println!("{top}");
        // skip if value already known
        if value_hash.contains_key(&top.clone()) {
            dir_stack.pop();
            continue 'main;
        }
        // if still more dirs to check
        let dirs: &Vec<Calculation> = &dir_hash[&top];
        let dir_index = *line_set.get(&top).unwrap_or(&0);
        if dir_index < dirs.len() {
            // go through all possible ways to solve
            let dir: &Calculation = &dirs[dir_index];
            let new_nodes = dir.can_calc(&value_hash);
            // if can not solve this way yet
            if new_nodes.len() > 0 {
                // if this has no nodes in previous line, add them to 'to add' stack
                let mut check_nodes = new_nodes.clone();
                check_nodes.extend(new_nodes.iter().filter(|item| cant_solve_with.entry(top.to_string()).or_default().contains(*item)).cloned());
                let illegal_nodes: Vec<String> = check_nodes.iter().filter(|item| line_set.contains_key(*item)).cloned().collect();
                if illegal_nodes.len() == 0 {
                    for node in &new_nodes {
                        dir_stack.push(node.clone());
                    }
                } else {
                    // list the nodes that block in cant solve with
                    cant_solve_with.entry(top.to_string()).or_default().extend(illegal_nodes);
                }
            // if can be solved this way
            } else {
                println!("found immed {top:?}");
                let val = dir.calc(&value_hash);
                value_hash.insert(top.clone(), val);
                dir_stack.pop();
                line_set.remove(&top.to_string());
                continue 'main;
            }
            line_set.insert(top.to_string(), dir_index+1);
        // if this is second time being reached
        } else {
            // try to calculate it
            for dir in dirs {
                let new_nodes = dir.can_calc(&value_hash);
                if new_nodes.len() == 0 { 
                    println!("found post-calc {top:?}");
                    let val = dir.calc(&value_hash);
                    value_hash.insert(top.clone(), val);
                    break;
                } else {
                    // for the remaining nodes, all of its illegal nodes are illegal for this one
                    for node in new_nodes {
                        if cant_solve_with.contains_key(&node) {
                            let illegal_nodes: Vec<String> = cant_solve_with[&node].clone().into_iter().collect();
                            cant_solve_with.entry(top.to_string()).or_default().extend(illegal_nodes);
                        }
                    }
                }
            }
            dir_stack.pop();
            line_set.remove(&top.to_string());
        }
        // mark that current check line includes this value
    }
    let res = value_hash.get(&search);
    println!("{res:?}");
}

fn adv_parse_line(line: &String, mut dir_hash: HashMap<String, Vec<Calculation>>) -> HashMap<String, Vec<Calculation>> {
    let split: Vec<String> = line.split(" ").map(|x| x.to_string()).collect();
    if split[2].eq("at") {
        let loc: Vec<isize> = split[3].split(",").map(|x| x.parse().unwrap()).collect();
        let dir: Calculation = Calculation::At([loc[0], loc[1]]);
        match dir_hash.get_mut(&split[0]) {
            Some(v) => v.push(dir),
            None => {
                dir_hash.insert(split[0].clone(), vec![dir]);
            }
        }
    } else if split[3].eq("from") {
        let loc: Vec<isize> = split[2].split(",").map(|x| x.parse().unwrap()).collect();
        let dir: Calculation = Calculation::From([loc[0], loc[1]], split[4].clone());
        match dir_hash.get_mut(&split[0]) {
            Some(v) => v.push(dir),
            None => {
                dir_hash.insert(split[0].clone(), vec![dir]);
            }
        }
        let dir = Calculation::From([-loc[0], -loc[1]], split[0].clone());
        match dir_hash.get_mut(&split[4]) {
            Some(v) => v.push(dir),
            None => {
                dir_hash.insert(split[4].clone(), vec![dir]);
            }
        }
    } else {
        let dir: Calculation = Calculation::Btw(split[3].clone(), split[5].clone());
        match dir_hash.get_mut(&split[0]) {
            Some(v) => v.push(dir),
            None => {
                dir_hash.insert(split[0].clone(), vec![dir]);
            }
        }
        let dir = Calculation::BtwOther(split[0].clone(), split[5].clone());
        match dir_hash.get_mut(&split[3]) {
            Some(v) => v.push(dir),
            None => {
                dir_hash.insert(split[3].clone(), vec![dir]);
            }
        }
        let dir = Calculation::BtwOther(split[0].clone(), split[3].clone());
        match dir_hash.get_mut(&split[5]) {
            Some(v) => v.push(dir),
            None => {
                dir_hash.insert(split[5].clone(), vec![dir]);
            }
        }
    };
    dir_hash
}


#[derive(Debug)]
enum Calculation {
    At([isize; 2]),
    From([isize; 2], String),
    Btw(String, String),
    BtwOther(String, String),
}

impl Calculation {
    fn calc(&self, value_hash: &HashMap<String, [isize; 2]>) -> [isize; 2] {
        match self {
            Calculation::At(loc) => *loc,
            Calculation::From(delta, node1) => {
                let prev_loc: [isize; 2] = value_hash[node1];
                std::array::from_fn(|i| prev_loc[i] + delta[i])
            },
            Calculation::Btw(node1, node2) => {
                std::array::from_fn(|i| (value_hash[node1][i] + value_hash[node2][i])/2)
            }
            Calculation::BtwOther(node1, node2) => {
                std::array::from_fn(|i| 2 * value_hash[node1][i] - value_hash[node2][i])
            }
        }
    }

    fn can_calc(&self, value_hash: &HashMap<String, [isize; 2]>) -> Vec<String> {
        match self {
            Calculation::At(_) => Vec::new(),
            Calculation::From(_, node1) => {
                if ! value_hash.contains_key(node1) {
                    vec![node1.clone()]
                } else {
                    Vec::new()
                }
            },
            Calculation::Btw(node1,node2) | Calculation::BtwOther(node1,node2) => {
                let mut ret = Vec::new();
                if ! value_hash.contains_key(node1) {
                    ret.push(node1.clone());
                }
                if ! value_hash.contains_key(node2) {
                    ret.push(node2.clone());
                }
                ret
            }
        }
    }
}


fn read_file(path: &String) -> String {
    std::fs::read_to_string(path).unwrap()
}
