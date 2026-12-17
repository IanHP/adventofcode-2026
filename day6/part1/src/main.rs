fn main() {
    // read and parse input
    let input: String = read_file(&"../test.txt".to_string());
    let (graph, max_node) = create_graph(&input);
    // create initial prev edge
    let mut dist_from_edge: Vec<usize> = vec![0; max_node+1];
    let mut prev_edge: Vec<usize> = Vec::new();
    for (index, node) in graph.iter().enumerate() {
        if node.len() > 0 && node.len() < 4 {
            prev_edge.push(index);
            dist_from_edge[index] = 1;
        }
    }
    // loop until reached center
    let mut dist = 1;
    while prev_edge.len() > 1 {
        dist = dist + 1;
        let mut new_edge: Vec<usize> = Vec::new();
        // search through all nodes connected to prev_edge
        for node in &prev_edge {
            for connected_node in &graph[*node] {
                if dist_from_edge[*connected_node] == 0 {
                    new_edge.push(*connected_node);
                    dist_from_edge[*connected_node] = dist;
                }
            }
        }
        // update 
        prev_edge = new_edge;
    }

    println!("{prev_edge:?}");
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
