use std::{
	cmp::Reverse,
	collections::HashMap,
};

use aoc::prelude::*;

fn main() {
	// ID -> occurence count
	let mut counter = HashMap::<i32, i32>::new();

	for num in input!()
		.trim()
		.split("\n")
		.map(|s| s.parse::<i32>().unwrap())
	{
		*counter.entry(num).or_insert(0) += 1;
	}

	let mut pairs = counter.iter().collect::<Vec<_>>();

	pairs.sort_by_key(|tup| Reverse(tup.1));

	let ans = pairs.iter().take(3).map(|(a, _)| *a).product::<i32>();

	ans!(ans);
}
