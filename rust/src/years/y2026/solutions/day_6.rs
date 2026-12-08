use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs,
};

use itertools::Itertools;
use petgraph::{
    graph::{self, NodeIndex},
    Graph, Undirected,
};

use crate::{
    defs::Solution,
    utils::grid::{Grid, GridNode},
};

type GridType = Grid<Option<NodeIndex>>;

pub struct Day6Solution {
    input: String,
    graph: Graph<i64, i32, Undirected>,
}

impl Solution<i64, i64> for Day6Solution {
    fn new(input_path: &str) -> Self {
        let input = Self::load_input(input_path);
        let graph = build_graph(&input);
        Self { input, graph }
    }

    fn get_input(&self) -> &str {
        &self.input
    }

    fn get_part_1_solution(&self) -> i64 {
        // let grid_l = (self.graph.node_count() as f64).sqrt() as usize;
        // let mut grid: GridType = Grid::from_items(vec![vec![None; grid_l]; grid_l]);

        // let origin = self
        //     .graph
        //     .node_indices()
        //     .find(|n| self.graph.neighbors(*n).count() == 2)
        //     .unwrap();

        // // Set first corner
        // grid.get_node_mut(0, 0).unwrap().value.replace(origin);

        // let three_conn_neighbors = self.graph.neighbors(origin).collect::<Vec<_>>();
        // let x_seed = three_conn_neighbors[0];
        // let y_seed = three_conn_neighbors[1];

        // grid.get_node_mut(1, 0).unwrap().value.replace(x_seed);
        // grid.get_node_mut(0, 1).unwrap().value.replace(y_seed);

        // // Build first row from origin's connections
        // for x in 1..(grid_l as isize - 1) {
        //     let conn = if x == grid_l as isize - 2 {
        //         // End, get node with 2 connections
        //         2
        //     } else {
        //         // Find node with 3 connections
        //         3
        //     };

        //     // Find node with 3 connections
        //     let node = grid.get_node(x, 0).unwrap().value.unwrap();
        //     let next_node_idx = self.find_first_neighbor_with_conns(node, conn).unwrap();
        //     grid.get_node_mut(x + 1, 0)
        //         .unwrap()
        //         .value
        //         .replace(next_node_idx);

        //     self.get_graph_csv(&grid);
        // }

        todo!()
    }

    fn get_part_2_solution(&self) -> i64 {
        todo!()
    }
}

impl Day6Solution {
    fn number_of_connections(&self, idx: NodeIndex) -> i64 {
        let graph = &self.graph;
        let mut deep_connections = 0;
        let mut visited = HashSet::new();
        let mut queue = VecDeque::new();
        queue.push_back(idx);

        while !queue.is_empty() {
            let node = queue.pop_front().unwrap();

            for n in graph.neighbors(node) {
                if !visited.insert(n) {
                    continue;
                }

                queue.push_back(n);
                deep_connections += 1;
            }
        }

        deep_connections
    }

    fn find_first_neighbor_with_conns<P: Fn(NodeIndex) -> bool>(
        &self,
        node: NodeIndex,
        conn_num: usize,
        predicate: Option<P>,
    ) -> Option<NodeIndex> {
        self.graph
            .neighbors(node)
            .find(|n| self.graph.neighbors(*n).count() == conn_num)
    }

    fn find_all_neighbors_with_conns(&self, node: NodeIndex, conn_num: usize) -> Vec<NodeIndex> {
        self.graph
            .neighbors(node)
            .filter(|n| self.graph.neighbors(*n).count() == conn_num)
            .collect()
    }

    fn get_graph_csv(&self, grid: &GridType) {
        let csv = grid
            .inner_data
            .iter()
            .map(|row| {
                row.iter()
                    .map(|item| {
                        item.value
                            .map(|v| format!("{}", self.graph.node_weight(v).unwrap()))
                            .unwrap_or("X".to_string())
                    })
                    .join(",")
            })
            .join("\n");

        fs::write(".qexclude.2026-6-grid.csv", csv).unwrap();
    }
}

fn build_graph(input: &str) -> Graph<i64, i32, Undirected> {
    let mut node_indicies = HashMap::new();
    let mut graph = Graph::new_undirected();
    for line in input.lines() {
        let mut dash_split = line.split('-');
        let num = dash_split
            .next()
            .map(|n| n.parse::<i64>().unwrap())
            .unwrap();
        let connectors_split = dash_split
            .next()
            .unwrap()
            .split(',')
            .map(|c| c.parse::<i64>().unwrap());
        if !node_indicies.contains_key(&num) {
            let idx = graph.add_node(num);
            node_indicies.insert(num, idx);
        }

        for conn in connectors_split {
            if !node_indicies.contains_key(&conn) {
                let idx = graph.add_node(conn);
                node_indicies.insert(conn, idx);
            }

            let a_idx = node_indicies.get(&num).unwrap();
            let b_idx = node_indicies.get(&conn).unwrap();

            if !graph.contains_edge(*a_idx, *b_idx) && !graph.contains_edge(*b_idx, *a_idx) {
                graph.add_edge(*a_idx, *b_idx, 0);
            }
        }
    }

    graph
}
