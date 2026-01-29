/***
 * Template to a Kattis solution.
 * 
 * Course litterature.
 * Course: DD1337 Programming
 * KTH Royal Institute of Technology
 * 
 * Author: Viola Söderlund <violaso@kth.se>
 * License: MIT
 * Latest change: 2025-09-04
 */

use std::io;

/// Kattis calls main function to run your solution.
fn main() {
    let mut input = String::new();

    // Keep looping until read line gets to EOF
    while io::stdin().read_line(&mut input).unwrap() > 0 {
        // Read the two meta numbers and process them into a vector
        let meta_numbers: Vec<u32> = input.split_whitespace().map(|number| 
            number.parse::<u32>().expect("You did not input the numbers correctly!")).collect();
        
        let n = meta_numbers[0] as usize;
        let m = meta_numbers[1] as usize;

        // Initialize all of the necessary vectors with safe capacities
        // They only need to be size n initially, but with the maximum number of commands, 
        // the necessary capacity could change to number of commands + amount of numbers
        let mut parents: Vec<usize> = vec![0; n + m + 1];
        let mut set_size: Vec<usize> = vec![0; n + m + 1];
        let mut set_sum: Vec<u64> = vec![0; n + m + 1];
        let mut id: Vec<usize> = vec![0; n + 1]; // id will always have the same amount of numbers

        // fill the vectors with correct numbers based on meta numbers
        for i in 1..=n {
            parents[i] = i;
            id[i] = i;
            set_size[i] = 1;
            set_sum[i] = i as u64;
        }

        // Create an instance of UnionFind with the vectors
        let mut union = UnionFind::new(parents, set_size, set_sum, id, n + 1);

        // Loop for each command in the scenario/test
        for _line in 0..m {
            input.clear();
            // Read the command and numbers/sets used
            io::stdin().read_line(&mut input).unwrap();
            let command: Vec<u32> = input.split_whitespace().map(|number| 
            number.parse::<u32>().expect("You did not input the numbers correctly!")).collect();

            // Match the command with the first number given
            match command[0] {
                1 => union.union(command[1] as usize, command[2] as usize), // Merge the two sets containing these numbers with eachother
                2 => union.move_number(command[1] as usize, command[2] as usize), // Move one number to the set containing the other number
                3 => union.return_number(command[1] as usize), // Give info on the set containing this number
                _ => println!("You did not input the commands correctly!")
            }
        }

        input.clear();
    }
}

// Custom struct to make things easier to look at/not need to pass vectors all the time
struct UnionFind {
    parents: Vec<usize>, // contains the roots of each number
    set_size: Vec<usize>, // contains the size of each set
    set_sum: Vec<u64>, // contains the sum of each set
    id: Vec<usize>, // contains the id of each number
    next_id: usize, // The id of the next available space in the id vector
}

impl UnionFind {
    // Constructor
    fn new(parents: Vec<usize>, set_size: Vec<usize>, set_sum: Vec<u64>, id: Vec<usize>, next_id: usize) -> Self {
        UnionFind { parents, set_size, set_sum, id, next_id }
    }

    // takes in two numbers and merges the two sets that contains each unless they are both in the same set
    fn union(&mut self, p: usize, q: usize) {
        let root_p = self.find(self.id[p]);
        let root_q = self.find(self.id[q]);

        // if they don't share root (not in the same set), merge the sets
        // combine the size and sum of the two sets and change the root of the smaller set to the root of the other set
        if root_p != root_q {
            if self.set_size[root_p] < self.set_size[root_q] || self.set_size[root_p] == self.set_size[root_q] {
                self.set_size[root_q] += self.set_size[root_p];
                self.set_sum[root_q] += self.set_sum[root_p];
                self.parents[root_p] = root_q;
            }else {
                self.set_size[root_p] += self.set_size[root_q];
                self.set_sum[root_p] += self.set_sum[root_q];
                self.parents[root_q] = root_p;
            }
        }
    }

    // takes in two numbers and if they aren't in the same set it moves the first number to the second numbers set
    fn move_number(&mut self, p: usize, q: usize) {
        let root_p = self.find(self.id[p]);
        let root_q = self.find(self.id[q]);

        if root_p != root_q {
            // remove all traces of p from it's set and add it all to q:s set
            self.set_size[root_p] -= 1;
            self.set_sum[root_p] -= p as u64;

            // Make a new id/node for p, so everything looking at p still retains the same root as before the switch
            self.id[p] = self.next_id;
            self.parents[self.next_id] = root_q;

            self.set_size[root_q] += 1;
            self.set_sum[root_q] += p as u64;

            // next empty id is incremented
            self.next_id += 1;
        }
    }

    // takes in a number and returns the size and sum of the set containing that number
    fn return_number(&self, p: usize) {
        let root = self.find(self.id[p]);
        println!("{} {}", self.set_size[root], self.set_sum[root]);
    }

    // Recursive function to "go up" the tree and eventually find the root of the set
    fn find(&self, p: usize) -> usize {
        if self.parents[p as usize] != p {
            self.find(self.parents[p])
        } else {
            p
        }
    }
}
