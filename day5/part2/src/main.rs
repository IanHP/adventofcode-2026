

fn main() {
    let input: String = read_file(&"../input.txt".to_string());
    // list of all ops
    let ops: Vec<[char; 3]> = parse_ops(&input);
    let mut total: i32 = 0;
    // create hasher that says if a number has been checked already
    let mut if_seen_hash: [bool; 10000] = [false; 10000];
    // create stack that holds each number to check
    let mut check_stack: Vec<usize> = Vec::new();
    // first value added in (0)
    (if_seen_hash, check_stack, total) = update_ds(if_seen_hash, check_stack, 0, 0);
    // while poppable, continue going through stack
    while check_stack.len() > 0 {
        let top_val = check_stack.pop().unwrap();
        for op in ops.iter() {
            let new_val = run_op(op, top_val);
            (if_seen_hash, check_stack, total) = update_ds(if_seen_hash, check_stack, total, new_val);
        }
    }
    println!("{total}");
}

fn update_ds(mut if_seen_hash: [bool; 10000], mut check_stack: Vec<usize>, mut total: i32, val: usize) -> ([bool; 10000], Vec<usize>, i32) {
    if val < 10000 && ! if_seen_hash[val] {
        if_seen_hash[val] = true;
        check_stack.push(val);
        total = total + val as i32;
    }
    (if_seen_hash, check_stack, total)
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
