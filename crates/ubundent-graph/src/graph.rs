//! Graph data structure for relationships.

use petgraph::stable_graph::{EdgeIndex, NodeIndex, StableGraph};
use petgraph::Direction;
use std::collections::HashMap;
use ubundent_core::{EventId, NodeId, RelationshipId, RelationshipType};

/// Relationship graph.
pub struct RelationshipGraph {
    graph: StableGraph<NodeData, EdgeData>,
    node_indices: HashMap<NodeId, NodeIndex>,
}

#[derive(Debug, Clone)]
pub struct NodeData {
    pub id: NodeId,
    pub label: String,
}

#[derive(Debug, Clone)]
pub struct EdgeData {
    pub id: RelationshipId,
    pub rel_type: RelationshipType,
    pub evidence: Vec<EventId>,
}

impl RelationshipGraph {
    /// Create a new empty graph.
    pub fn new() -> Self {
        Self { graph: StableGraph::new(), node_indices: HashMap::new() }
    }

    /// Add a node to the graph.
    pub fn add_node(
        &mut self,
        node_id: NodeId,
        label: String,
    ) -> NodeIndex {
        if let Some(&idx) = self.node_indices.get(&node_id) {
            idx
        } else {
            let idx = self.graph.add_node(NodeData { id: node_id.clone(), label });
            self.node_indices.insert(node_id, idx);
            idx
        }
    }

    /// Add an edge to the graph.
    pub fn add_edge(
        &mut self,
        source: NodeId,
        target: NodeId,
        edge_data: EdgeData,
    ) -> EdgeIndex {
        let source_idx = self.add_node(source.clone(), source.to_string());
        let target_idx = self.add_node(target.clone(), target.to_string());
        self.graph.add_edge(source_idx, target_idx, edge_data)
    }

    /// Get a node index.
    pub fn node_index(
        &self,
        node_id: &NodeId,
    ) -> Option<NodeIndex> {
        self.node_indices.get(node_id).copied()
    }

    /// Get node data.
    pub fn node_data(
        &self,
        idx: NodeIndex,
    ) -> Option<&NodeData> {
        self.graph.node_weight(idx)
    }

    /// Get edge data.
    pub fn edge_data(
        &self,
        idx: EdgeIndex,
    ) -> Option<&EdgeData> {
        self.graph.edge_weight(idx)
    }

    /// Get neighbors of a node.
    pub fn neighbors(
        &self,
        node_id: &NodeId,
        direction: Direction,
    ) -> Vec<NodeIndex> {
        if let Some(idx) = self.node_index(node_id) {
            self.graph.neighbors_directed(idx, direction).collect()
        } else {
            Vec::new()
        }
    }

    /// Get all node indices.
    pub fn node_indices(&self) -> impl Iterator<Item = NodeIndex> + '_ {
        self.graph.node_indices()
    }

    /// Get edges from a node.
    pub fn edges(
        &self,
        node: NodeIndex,
    ) -> impl Iterator<Item = petgraph::stable_graph::EdgeReference<'_, EdgeData>> + '_ {
        self.graph.edges(node)
    }

    /// Get edge endpoints.
    pub fn edge_endpoints(
        &self,
        edge: EdgeIndex,
    ) -> Option<(NodeIndex, NodeIndex)> {
        self.graph.edge_endpoints(edge)
    }

    /// Check if graph contains node.
    pub fn contains_node(
        &self,
        node_id: &NodeId,
    ) -> bool {
        self.node_indices.contains_key(node_id)
    }

    /// Number of nodes.
    pub fn node_count(&self) -> usize {
        self.graph.node_count()
    }

    /// Number of edges.
    pub fn edge_count(&self) -> usize {
        self.graph.edge_count()
    }
}

impl Default for RelationshipGraph {
    fn default() -> Self {
        Self::new()
    }
}
