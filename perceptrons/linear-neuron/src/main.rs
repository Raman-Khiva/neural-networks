mod operations {
    pub fn linear(x: i32) -> i32 {
        2 * x + 3
    }
}

#[allow(dead_code)]
mod perceptron {
    pub fn model() -> i32 {
        8 + 6
    }
}

// dataset module
pub mod dataset {
    use crate::operations;
    // static dataset
    pub fn dataset() -> Vec<(i32, i32)> {
        vec![
            (495, 993),
            (30, 63),
            (52, 107),
            (1271, 2545),
            (2088, 4179),
            (1507, 3017),
            (965, 1933),
            (2912, 5827),
            (1101, 2205),
            (1029, 2061),
            (2999, 6001),
            (2966, 5935),
            (1431, 2865),
            (1992, 3987),
            (2561, 5125),
            (2280, 4563),
            (1756, 3515),
            (1835, 3673),
            (829, 1661),
            (276, 555),
            (1529, 3061),
            (958, 1919),
            (2087, 4177),
            (1741, 3485),
            (2264, 4531),
            (2455, 4913),
            (1682, 3367),
            (534, 1071),
            (1198, 2399),
            (575, 1153),
            (734, 1471),
            (2823, 5649),
            (873, 1749),
            (356, 715),
            (946, 1895),
            (1136, 2275),
            (106, 215),
            (1961, 3925),
            (111, 225),
            (2566, 5135),
            (819, 1641),
            (2609, 5221),
            (710, 1423),
            (1591, 3185),
            (554, 1111),
            (2229, 4461),
            (2709, 5421),
            (1764, 3531),
            (1527, 3057),
            (2728, 5459),
        ]
    }

    // generate dataset
    pub fn generate(n: i32) -> Vec<(i32, i32)> {
        let mut sample: Vec<(i32, i32)> = vec![];

        // let rng = rand::rng();

        for _ in 0..n {
            let x: i32 = rand::random_range(0..3000);
            let y = operations::linear(x);

            sample.push((x, y));
        }

        sample
    }
}

fn main() {
    //main function
    println!("Hello, world!");

    let dataset = dataset::dataset();

    print!("[");
    for datapoint in dataset.iter() {
        print!("({}, {}), ", datapoint.0, datapoint.1);
    }

    println!("]");
}
