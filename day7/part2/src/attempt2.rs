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
    dir_hash = hyper_advanced(dir_hash);
    // value hash: which nodes are known
    let mut value_hash: HashMap<String, [isize;2]> = HashMap::new();
    let look = "X".to_string();
    let mut calc_num = 0;
    // while the key value is not known
    while ! value_hash.contains_key(&look) {
        let mut remove_nodes: Vec<String> = Vec::new();
        let mut any_success = false;
        // go through ever single node
        for (node, calcs) in dir_hash.iter() {
            // through every single calc
            for calc in calcs {
                // if calc is possible
                if calc.can_calc(&value_hash).len() == 0 {
                    remove_nodes.push(node.clone()); // to remove
                    let val = calc.calc(&value_hash);
                    value_hash.insert(node.clone(), val);
                    calc_num = calc_num + 1;
                    //println!("{calc_num}");
                    any_success = true;
                    break;
                }
            }
        }
        for remove_node in remove_nodes {
            dir_hash.remove(&remove_node);
        }
        if ! any_success {
            //println!("{dir_hash:?}");
            break;
        }
    }
    let fin_val = value_hash.get(&look).unwrap();
    println!("{fin_val:?}")
}

fn hyper_advanced(mut dir_hash: HashMap<String, Vec<Calculation>>) -> HashMap<String, Vec<Calculation>> {
    // go through ever single node
    let mut to_add: HashMap<String, Vec<Calculation>> = HashMap::new();
    for (node3, calcs) in dir_hash.iter() {
        // through every single calc
        for calc in calcs {
            match calc {
                // if it is a typical between
                Calculation::Btw(node1, node2) => {
                    // find calc that calc left (node1) from middle (node3). Can calc middle (node3) from right (node2) (same) and right (node2) from middle (node3) (-)
                    let res = find_calc(&node1, node3, &dir_hash);
                    if let Ok(dist) = res {
                        let dir = Calculation::From(dist, node2.clone());
                        to_add.entry(node3.clone()).or_default().push(dir);
                        let dist = [dist[0]*-1, dist[0]*-1];
                        let dir = Calculation::From(dist, node3.clone());
                        to_add.entry(node2.clone()).or_default().push(dir);

                    }
                    // find calc that connects right (node3) and middle (node3). Can calc middle (node3) from left (node1) (same) and left (node1) from middle (node3) (-)
                    let res = find_calc(&node2, node3, &dir_hash);
                    if let Ok(dist) = res {
                        let dir = Calculation::From(dist, node3.clone());
                        to_add.entry(node1.clone()).or_default().push(dir);
                        let dist = [dist[0]*-1, dist[0]*-1];
                        let dir = Calculation::From(dist, node1.clone());
                        to_add.entry(node3.clone()).or_default().push(dir);
                    }
                    // find calc that calc right (node3) from left (node1). Can calc middle (node2) from left (same) and right (node3) from middle (same)
                    let res = find_calc(node3, node1, &dir_hash);
                }
                _ => ()
            }
        }
    }

    for (key, values) in to_add {
        dir_hash.entry(key).or_default().extend(values);
    }
    dir_hash
}

fn find_calc(for_node: &String, with_node: &String, dir_hash: &HashMap<String, Vec<Calculation>>) -> Result<[isize;2],()> {
    // finds a calculation that calcs the for_node with the with_node
    for calc in &dir_hash[for_node] {
        match calc {
            Calculation::From(loc, node1) => {
                if node1 == with_node {
                    println!("success");
                    return Ok(*loc)
                }
            }
            _ => (),
        }
    }
    Err(())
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
