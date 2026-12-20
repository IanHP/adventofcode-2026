
use std::collections::VecDeque;
use nalgebra::{DMatrix};



fn main() {
    // read and parse input
    let input: String = read_file(&"../input.txt".to_string());
    let (graph, max_node) = create_graph(&input);
    // create coordinate graphs
    let (x_loc, y_loc) = find_coords(&graph, max_node);
    // create delta transform
    let pos1: [isize; 2] = [47,30];
    let pos2: [isize; 2] = [29,59];
    let transform = create_transform(&x_loc, &y_loc, &pos1, &pos2);
    println!("{transform:?}");
    // find location of 2026 (or ig like 7)
    let new_node: usize = 2026;
    let new_pos1: DMatrix<isize> = DMatrix::from_row_slice(2, 1, &[x_loc[1], y_loc[1]]);
    let new_pos2: DMatrix<isize> = DMatrix::from_row_slice(2, 1, &[x_loc[new_node], y_loc[new_node]]);
    let new_delta = &new_pos2 - &new_pos1;
    let old_delta = transform * new_delta;
    let final_pos = DMatrix::from_row_slice(2, 1, &pos1) + old_delta;
    println!("{final_pos:?}");

}

fn create_transform(x_loc: &Vec<isize>, y_loc: &Vec<isize>, pos1: &[isize; 2], pos2: &[isize; 2]) -> DMatrix<isize> {
    // find distance in OLD coords
    let old_pos1: DMatrix<isize> = DMatrix::from_row_slice(2, 1, pos1);
    let old_pos2: DMatrix<isize> = DMatrix::from_row_slice(2, 1, pos2);
    let old_delta = &old_pos2 - &old_pos1;
    // find distance in NEW coords
    let new_pos1: DMatrix<isize> = DMatrix::from_row_slice(2, 1, &[x_loc[1], y_loc[1]]);
    let new_pos2: DMatrix<isize> = DMatrix::from_row_slice(2, 1, &[x_loc[2], y_loc[2]]);
    let new_delta = &new_pos2 - &new_pos1;
    println!("old: {old_delta:?}\nnew: {new_delta:?}");
    // create the transform
    let mut transform: DMatrix<isize> = DMatrix::from_row_slice(2, 2, &[1, 0, 0, 1]);
    transform = if old_delta[0].abs() != new_delta[0].abs() {
        &transform * &DMatrix::from_row_slice(2, 2, &[0, 1, 1, 0])
    } else {
        transform
    };
    let new_delta = &transform * &new_delta;
    transform = if old_delta[0] == -new_delta[0] {
        &transform * &DMatrix::from_row_slice(2, 2, &[-1, 0, 0, 1])
    } else {
        transform
    };
    if old_delta[1] == -new_delta[1] {
        &transform * &DMatrix::from_row_slice(2, 2, &[1, 0, 0, -1])
    } else {
        transform
    }
}


fn find_coords(graph: &Vec<Vec<usize>>, max_node: usize) -> (Vec<isize>, Vec<isize>) {
    // find any corner
    let mut corner: usize = 0;
    let mut x_loc: Vec<isize> = vec![-1; max_node+1];
    let mut y_loc: Vec<isize> = vec![-1; max_node+1];

    for node in 0..graph.len() {
        if node_type(node, graph) == 2 {
            corner = node;
            x_loc[corner] = 0;
            y_loc[corner] = 0;
            break;
        }
    }
    // create line one
    let mut curr_q: VecDeque<usize> = VecDeque::new();
    curr_q.push_back(corner);
    // keep getting next and adding them into queue until reaching end
    while node_type(*curr_q.back().unwrap(), graph) != 2 || curr_q.len() == 1 {
        let curr = *curr_q.back().unwrap();
        let next = get_next_in_line(curr, graph, &x_loc);
        curr_q.push_back(next);
        x_loc[next] = x_loc[curr] + 1;
        y_loc[next] = 0;
    }
    // go through each future layer
    loop {
        let mut next_q: VecDeque<usize> = VecDeque::new();
        // complete current layer
        while curr_q.len() > 0 {
            let curr = curr_q.pop_front().unwrap();
            // get one above
            let next: usize = get_above(curr, graph, &x_loc);
            next_q.push_back(next);
            x_loc[next] = x_loc[curr];
            y_loc[next] = y_loc[curr] + 1;
        }
        curr_q = next_q;
        if node_type(*curr_q.front().unwrap(), graph) == 2 {
            break;
        }
    }


    (x_loc, y_loc)
}


fn get_above(curr: usize, graph: &Vec<Vec<usize>>, x_loc: &Vec<isize>) -> usize {
    for next in graph[curr].clone() {
        if x_loc[next] == -1 {
            return next;
        }
    }
    panic!("Has no valid above node");
}

fn get_next_in_line(curr: usize, graph: &Vec<Vec<usize>>, x_loc: &Vec<isize>) -> usize {
    for next in graph[curr].clone() {
        if node_type(next, graph) <= 3 && x_loc[next] == -1 {
            return next;
        }
    }
    panic!("Has no valid next node");
}


fn node_type(node: usize, graph: &Vec<Vec<usize>>) -> usize {
    graph[node].len()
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