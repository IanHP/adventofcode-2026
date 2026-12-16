use std::collections::HashMap;


fn main() {
    // read in the file 
    let input: String = read_file(&"../input.txt".to_string());
    let barcodes: Vec<String> = input.lines().map(String::from).collect();
    let color_list: Vec<char> = ['r', 'o', 'y', 'g', 'b', 'v'].to_vec();
    let mut total_count = 0;
    // for each line
    for barcode in barcodes {
        // get length of line
        let bar_list: Vec<char> = barcode.chars().collect();
        let length: usize = bar_list.len();
        // dict1: each color, vec2: each length, vec3: each location the color must be for this length
        let mut colors: HashMap<char, Vec<Vec<usize>>> = HashMap::new();
        // for each potential length, create the vector
        for color in color_list.iter() {
            let mut temp: Vec<Vec<usize>> = Vec::new();
            for _pot_length in 1..=length {
                temp.push(Vec::new());
            }
            colors.insert(*color, temp);
        }
        // for each character: 
        for (index, color) in bar_list.iter().enumerate() {
            // if fake
            if *color == '?' {
                continue;
            }
            // for every possible length
            for pot_length in 1..=length {
                // where it needs to be placed
                colors.entry(*color).or_default()[pot_length-1].push(index % pot_length);
            }
        }
        // Go through each potential length
        'length: for pot_length in 1..=length {
            // go through each color
            let mut op: Vec<char> = vec!['-'; pot_length];
            for color in color_list.iter() {
                // go through each instance of color
                for loc in colors.entry(*color).or_default()[pot_length-1].iter() {
                    // check of position open. If it is, go to next length
                    if op[*loc] == '-' || op[*loc] == *color {
                        op[*loc] = *color;
                    } else {
                        continue 'length;
                    }
                }
            }
            // if all colors added in, return max pos.
            println!("{pot_length}");
            total_count = total_count + pot_length;
            break;
        }
    }
    println!("{total_count}");
}



fn read_file(path: &String) -> String {
    std::fs::read_to_string(path).unwrap()
}
