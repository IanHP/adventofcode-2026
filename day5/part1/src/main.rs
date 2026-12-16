use std::collections::HashSet;


fn main() {
    let input: String = read_file(&"../input.txt".to_string());
    // list of all ops
    let ops: Vec<[char; 3]> = parse_ops(&input);
    // create number storage
    const OP_COUNT: usize = 3;
    let mut results: [HashSet<usize>; OP_COUNT+1] = std::array::from_fn(|_| HashSet::new());
    results[0].insert(0);
    // for each # of operation
    for op_num in 1..OP_COUNT+1 {
        // for each value in the previous one
        for val in results[op_num-1].clone().into_iter() {
            // for each operation type
            for op in ops.iter() {
                let new_val = run_op(op, val);
                results[op_num].insert(new_val);
            }
        }
    }
    let sum: usize = results[OP_COUNT].iter().sum();
    println!("{sum}");
}



fn run_op(op: &[char; 3], inp: usize) -> usize {
    if op[0] == '*' {
        inp * op[1].to_digit(10).unwrap() as usize
    } else if op[0] == '/' {
        inp / op[1].to_digit(10).unwrap() as usize
    } else if op[0] == '>' {
        let inp_str: Vec<char> = inp.to_string().chars().collect();
        let mut op_str: Vec<char> = Vec::new();
        for c in &inp_str {
            if *c == op[1] {
                op_str.push(op[2]);
            } else {
                op_str.push(*c);
            }
        }
        op_str.iter().collect::<String>().parse().unwrap()
    } else if op[0] == 'o' {
        format!("{:o}", inp).parse().unwrap()
    } else if op[0] == 'b' {
        let inp_str: Vec<char> = inp.to_string().chars().collect();
        let inp_str2: Vec<char> = inp_str[0..inp_str.len()-1].to_vec();
        if inp_str2.len() > 0 {
            inp_str2.iter().collect::<String>().parse().unwrap()
        } else {
            0
        }
    } else if op[0] == 'a' {
        let mut inp_str: Vec<char> = inp.to_string().chars().collect();
        inp_str.push(op[1]);
        inp_str.iter().collect::<String>().parse().unwrap()
    } else {
        panic!("{op:?}")
    }

}


fn parse_ops(input: &String) -> Vec<[char; 3]> {
    // basic parse
    let ops: Vec<String> = input[1..input.len()-1].split("] [").map(String::from).collect();
    // go through each op
    let mut ret: Vec<[char; 3]> = Vec::new();
    for op in ops {
        if op.starts_with("*") {
            ret.push(['*', op.chars().nth(1).unwrap(), ' ']);
        } else if op.starts_with("/") {
            ret.push(['/', op.chars().nth(1).unwrap(), ' ']);
        } else if op.contains("->") {
            ret.push(['>', op.chars().nth(0).unwrap(), op.chars().nth(3).unwrap()]);
        } else if op.starts_with("o") {
            ret.push(['o', ' ', ' ']);
        } else if op.starts_with("b") {
            ret.push(['b', ' ', ' ']);
        } else {
            ret.push(['a', op.chars().nth(0).unwrap(), ' ']);
        }
    }
    ret
}

fn read_file(path: &String) -> String {
    std::fs::read_to_string(path).unwrap()
}
