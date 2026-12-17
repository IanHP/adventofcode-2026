use std::collections::VecDeque;
use good_lp::{constraint, default_solver, variable, variables, Expression, Solution, SolverModel, Variable};

fn main() {
    // read and parse input
    let input: String = read_file(&"../test.txt".to_string());
    let (graph, max_node) = create_graph(&input);
    // create the left side of the matrix
    let mut a: Vec<Vec<isize>> = Vec::new();
    a.push(vec![1,0,-1,0,0]);
    a.push(vec![0,1,1,0,0]);
    a.push(vec![1,0,0,-1,0]);
    a.push(vec![0,1,0,1,0]);
    a.push(vec![1,0,0,0,-1]);
    a.push(vec![0,1,0,0,1]);
    // known coordinates
    //let node1: usize = 1; let x1= 47; let y1 = 30;
    //let node2: usize = 2; let x2= 29; let y2 = 59;
    //let node3: usize = 3; let x3= 56; let y3 = 35;
    let node1: usize = 1; let x1= 11; let y1 = 20;
    let node2: usize = 2; let x2= 10; let y2 = 22;
    let node3: usize = 3; let x3= 12; let y3 = 20;
    // distance from each coordinate to node of interest
    let goal: usize = 7;
    let dist1: isize = distance(node1, goal, &graph, max_node);
    let dist2: isize = distance(node2, goal, &graph, max_node);
    let dist3: isize = distance(node3, goal, &graph, max_node);
    // create solution vector
    let v: Vec<isize> = vec![x1, y1+dist1, x2, y2+dist2, x3, y3+dist3];
    println!("{v:?}");
    // solve the system. Specifically for x and y.
    let result = solve_system(a, v, dist1, dist2, dist3);

    println!("{result:?}");
}


fn solve_system(a: Vec<Vec<isize>>, v: Vec<isize>, dist1: isize, dist2: isize, dist3: isize) -> Vec<f64> {
    // create constraints
    let mut vars = variables!();
    let mut var_list: Vec<Variable> = Vec::new();
    var_list.push(vars.add(variable()));
    var_list.push(vars.add(variable()));
    var_list.push(vars.add(variable().min(0).max(dist1 as f64)));
    var_list.push(vars.add(variable().min(0).max(dist2 as f64)));
    var_list.push(vars.add(variable().min(0).max(dist3 as f64)));
    // set up optimization
    let objective: Expression = Expression::from(0);
    // create matrix
    let mut model = vars.minimise(objective).using(default_solver);
    for (row, rhs) in a.iter().zip(v) {
        let lhs: Expression = row.iter().zip(&var_list).map(|(&c, &x)| c as f64 * x).sum();
        model = model.with(constraint!(lhs == rhs as f64));
    }
    let solution = model.solve().unwrap();
    var_list.iter().map(|&x| solution.value(x)).take(2).collect()
}


fn distance(node1: usize, node2: usize, graph: &Vec<Vec<usize>>, max_node: usize) -> isize {   
    // setup found hashmap
    let mut if_found: Vec<isize> = vec![-1; max_node+1];
    if_found[node1] = 0;
    // setup queue
    let mut queue: VecDeque<usize> = VecDeque::new();
    queue.push_back(node1);
    while queue.len() > 0 {
        let top_node: usize = queue.pop_front().unwrap();
        let top_node_dist: isize = if_found[top_node];
        for new_node in &graph[top_node] {
            if if_found[*new_node] < 0 {
                if *new_node == node2 {
                    return top_node_dist+1;
                }
                if_found[*new_node] = top_node_dist+1;
                queue.push_back(*new_node);
            }
        }
    }
    -1
}



fn create_graph(input: &String) -> (Vec<Vec<usize>>, usize) {
    // get size
    let mut max: usize = 0;
    for line in input.lines() {
        let temp: Vec<&str> = line.split("-").collect();
        let num1: usize = temp[0].parse().unwrap();
        if num1 > max {
            max = num1;
        }
        let nums2: Vec<usize> = temp[1].split(",").map(|x| x.parse().unwrap()).collect();
        for num2 in nums2 {
            if num2 > max {
                max = num2;
            }   
        }
    }
    let mut graph: Vec<Vec<usize>> = vec![Vec::<usize>::new(); max+1];
    for line in input.lines() {
        let temp: Vec<&str> = line.split("-").collect();
        let num1: usize = temp[0].parse().unwrap();
        let nums2: Vec<usize> = temp[1].split(",").map(|x| x.parse().unwrap()).collect();
        for num2 in nums2 {
            graph[num1].push(num2);
            graph[num2].push(num1);
        }
    }

    (graph, max)
}


fn read_file(path: &String) -> String {
    std::fs::read_to_string(path).unwrap()
}