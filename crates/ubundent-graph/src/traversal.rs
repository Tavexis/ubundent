//! Graph traversal algorithms.

use crate::graph::RelationshipGraph;
use petgraph::stable_graph::NodeIndex;
use petgraph::visit::EdgeRef;
use petgraph::Direction;
use ubundent_core::{CoreResult, NodeId};

/// Traversal utilities for the relationship graph.
pub struct GraphTraversal<'a> {
    graph: &'a RelationshipGraph,
}

impl<'a> GraphTraversal<'a> {
    /// Create a new traversal.
    pub fn new(graph: &'a RelationshipGraph) -> Self {
        Self { graph }
    }

    /// Find all paths between two nodes (bounded depth).
    pub fn find_paths(
        &self,
        from: &NodeId,
        to: &NodeId,
        max_depth: usize,
    ) -> CoreResult<Vec<Vec<NodeIndex>>> {
        let from_idx = self
            .graph
            .node_index(from)
            .ok_or_else(|| ubundent_core::CoreError::other("source node not found"))?;
        let to_idx = self
            .graph
            .node_index(to)
            .ok_or_else(|| ubundent_core::CoreError::other("target node not found"))?;

        let mut paths = Vec::new();
        let mut stack = vec![(from_idx, vec![from_idx], 0)];

        while let Some((current, path, depth)) = stack.pop() {
            if depth > max_depth {
                continue;
            }

            if current == to_idx {
                paths.push(path);
                continue;
            }

            if let Some(node_data) = self.graph.node_data(current) {
                for neighbor in self.graph.neighbors(&node_data.id, Direction::Outgoing) {
                    if !path.contains(&neighbor) {
                        let mut new_path = path.clone();
                        new_path.push(neighbor);
                        stack.push((neighbor, new_path, depth + 1));
                    }
                }
            }
        }

        Ok(paths)
    }

    /// Find subgraph within N hops of a node.
    pub fn subgraph(
        &self,
        center: &NodeId,
        hops: usize,
    ) -> CoreResult<RelationshipGraph> {
        let center_idx = self
            .graph
            .node_index(center)
            .ok_or_else(|| ubundent_core::CoreError::other("center node not found"))?;

        let mut subgraph = RelationshipGraph::new();
        let mut visited = std::collections::HashSet::new();
        let mut queue = std::collections::VecDeque::new();

        queue.push_back((center_idx, 0));
        visited.insert(center_idx);

        while let Some((current, depth)) = queue.pop_front() {
            if depth > hops {
                continue;
            }

            // Add node to subgraph
            if let Some(node_data) = self.graph.node_data(current) {
                subgraph.add_node(node_data.id.clone(), node_data.label.clone());
            }

            // Add outgoing edges and neighbors
            for edge_ref in self.graph.edges(current) {
                let target = edge_ref.target();
                if let Some(edge_data) = self.graph.edge_data(edge_ref.id()) {
                    subgraph.add_edge(
                        self.graph.node_data(current).unwrap().id.clone(),
                        self.graph.node_data(target).unwrap().id.clone(),
                        edge_data.clone(),
                    );
                }

                if !visited.contains(&target) && depth < hops {
                    visited.insert(target);
                    queue.push_back((target, depth + 1));
                }
            }
        }

        Ok(subgraph)
    }

    /// Detect cycles in the graph.
    pub fn detect_cycles(&self) -> Vec<Vec<NodeIndex>> {
        let mut cycles = Vec::new();
        let mut visited = std::collections::HashSet::new();
        let mut rec_stack = std::collections::HashSet::new();
        let mut path = Vec::new();

        fn dfs(
            graph: &RelationshipGraph,
            node: NodeIndex,
            visited: &mut std::collections::HashSet<NodeIndex>,
            rec_stack: &mut std::collections::HashSet<NodeIndex>,
            path: &mut Vec<NodeIndex>,
            cycles: &mut Vec<Vec<NodeIndex>>,
        ) {
            visited.insert(node);
            rec_stack.insert(node);
            path.push(node);

            for edge_ref in graph.edges(node) {
                let target = edge_ref.target();
                if !visited.contains(&target) {
                    dfs(graph, target, visited, rec_stack, path, cycles);
                } else if rec_stack.contains(&target) {
                    // Found a cycle
                    if let Some(pos) = path.iter().position(|&n| n == target) {
                        cycles.push(path[pos..].to_vec());
                    }
                }
            }

            rec_stack.remove(&node);
            path.pop();
        }

        for node_idx in self.graph.node_indices() {
            if !visited.contains(&node_idx) {
                dfs(self.graph, node_idx, &mut visited, &mut rec_stack, &mut path, &mut cycles);
            }
        }

        cycles
    }

    /// Topological sort (for DAGs).
    pub fn topological_sort(&self) -> CoreResult<Vec<NodeIndex>> {
        let mut in_degree = std::collections::HashMap::new();
        let mut result = Vec::new();

        // Calculate in-degrees
        for node_idx in self.graph.node_indices() {
            in_degree.insert(node_idx, 0);
        }

        for node_idx in self.graph.node_indices() {
            for edge_ref in self.graph.edges(node_idx) {
                let target = edge_ref.target();
                *in_degree.get_mut(&target).unwrap() += 1;
            }
        }

        // Kahn's algorithm
        let mut queue: std::collections::VecDeque<NodeIndex> = in_degree
            .iter()
            .filter(|(_, &deg)| deg == 0)
            .map(|(&idx, _)| idx)
            .collect();

        while let Some(idx) = queue.pop_front() {
            result.push(idx);

            for edge_ref in self.graph.edges(idx) {
                let target = edge_ref.target();
                let deg = in_degree.get_mut(&target).unwrap();
                *deg -= 1;
                if *deg == 0 {
                    queue.push_back(target);
                }
            }
        }

        if result.len() != self.graph.node_count() {
            return Err(ubundent_core::CoreError::other(
                "graph contains cycles, cannot topologically sort",
            ));
        }

        Ok(result)
    }
}
