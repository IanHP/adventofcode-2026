use std::collections::HashMap;


fn main() {
    // read and parse input
    let input: String = read_file(&"../input.txt".to_string());
    // create direction hash map
    let mut dir_hash: HashMap<String, Vec<Calculation>> = HashMap::new();
    for line in input.lines().map(|x| x.to_string()) {
        let (name, dir) = basic_parse_line(&line);
        dir_hash.insert(name, vec![dir]);
    }
    for line in input.lines().map(|x| x.to_string()) {
        dir_hash = adv_parse_line(&line, dir_hash);
    }
    // create stack and value_hash
    let mut value_hash: HashMap<String, [isize;2]> = HashMap::new();
    while ! value_hash.contains_key("X") {
        let mut dir_stack: Vec<String> = Vec::new();
        let mut stack_hash: HashMap<String, bool> = HashMap::new();
        // start the search
        dir_stack.push("X".to_string());
        stack_hash.insert("X".to_string(), true);
        while dir_stack.len() > 0 {
            let top: String = dir_stack.last().unwrap().clone();
            let dirs: &Vec<Calculation> = &dir_hash[&top];
            let mut count = 0;
            for dir in dirs {
                let new_nodes = dir.can_calc(&value_hash);
                if new_nodes.len() > 0 {
                    println!("{top:?} needs {new_nodes:?}");
                    for node in &new_nodes {
                        if ! stack_hash.contains_key(node) {
                            dir_stack.push(node.clone());
                            stack_hash.insert(node.clone(), true);
                            count = count + 1;
                        }
                    }
                } else {
                    let val = dir.calc(&value_hash);
                    value_hash.insert(top.clone(), val);
                    dir_stack.pop();
                    count = 1;
                }
            }
            if count == 0 {
                dir_stack.pop();
            }
        }
    }
    let res = value_hash.get("X");
    println!("{res:?}");
}

fn adv_parse_line(line: &String, mut dir_hash: HashMap<String, Vec<Calculation>>) -> HashMap<String, Vec<Calculation>> {
    let split: Vec<String> = line.split(" ").map(|x| x.to_string()).collect();
    if split[3].eq("from") {
        let loc: Vec<isize> = split[2].split(",").map(|x| x.parse().unwrap()).collect();
        let dir = Calculation::From([-loc[0], -loc[1]], split[0].clone());
        if ! dir_hash.contains_key(&split[4]) {
            dir_hash.insert(split[4].clone(), vec![dir]);
        } else {
            dir_hash.entry(split[4].clone()).or_default().push(dir);
        }
    } else if split[2].eq("between") {
        let dir = Calculation::BtwOther(split[0].clone(), split[5].clone());
        if ! dir_hash.contains_key(&split[3]) {
            dir_hash.insert(split[3].clone(), vec![dir]);
        } else {
            dir_hash.entry(split[4].clone()).or_default().push(dir);
        }
        let dir = Calculation::BtwOther(split[0].clone(), split[3].clone());
        if ! dir_hash.contains_key(&split[5]) {
            dir_hash.insert(split[5].clone(), vec![dir]);
        } else {
            dir_hash.entry(split[4].clone()).or_default().push(dir);
        }
    };
    dir_hash
}


fn basic_parse_line(line: &String) -> (String, Calculation) {
    let split: Vec<String> = line.split(" ").map(|x| x.to_string()).collect();
    let dir: Calculation = if split[2].eq("at") {
        let loc: Vec<isize> = split[3].split(",").map(|x| x.parse().unwrap()).collect();
        Calculation::At([loc[0], loc[1]])
    } else if split[3].eq("from") {
        let loc: Vec<isize> = split[2].split(",").map(|x| x.parse().unwrap()).collect();
        Calculation::From([loc[0], loc[1]], split[4].clone())
    } else {
        Calculation::Btw(split[3].clone(), split[5].clone())
    };

    (split[0].clone(), dir)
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
