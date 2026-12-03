use std::{collections::VecDeque, ops::Sub};

use crate::grid::{Grid, Point};

pub trait UnweightedGraph {
    type Node: Copy;
    // type Weight: PartialEq + PartialOrd + Sub + Add + Zero;

    fn adjacent(&self, v: Self::Node) -> impl Iterator<Item = Self::Node>;

    // The number of vertices
    fn size(&self) -> usize;

    fn all(&self) -> impl Iterator<Item = Self::Node>;

    // Ignores weights
    fn bfs(&self, src: Self::Node) -> Search<Self::Node>
    where
        Self::Node: NodeIndex,
    {
        let mut queue: VecDeque<Self::Node> = VecDeque::new();

        let mut visited: Vec<Option<usize>> = vec![None; self.size()];
        let mut pred: Vec<Option<Self::Node>> = vec![None; self.size()];

        visited[src.idx()] = Some(0);

        queue.push_back(src);
        while let Some(u) = queue.pop_front() {
            let parent_dist = visited[u.idx()]
                .expect("BFS must have visited node's parent so it must have a distance");
            for v in self.adjacent(u) {
                if visited[v.idx()] == None {
                    visited[v.idx()] = Some(parent_dist + 1);
                    pred[v.idx()] = Some(u);
                }
            }
        }
        Search {
            distance: visited,
            predecessor: pred,
        }
    }

    fn topological_sort(&self) -> Result<Vec<Self::Node>, Self::Node>
    where
        Self::Node: NodeIndex,
        Self: Sized,
    {
        let mut sorted = vec![];

        let nodes: Vec<_> = self.all().collect();

        let mut permanent_mark = vec![false; nodes.len()];
        let mut temporary_mark = vec![false; nodes.len()];

        while let Some(n) = permanent_mark
            .iter()
            .enumerate()
            .filter(|&(_, &m)| !m)
            .next()
            .map(|(i, _)| nodes[i])
        {
            topological_dfs(
                self,
                &mut sorted,
                &mut permanent_mark,
                &mut temporary_mark,
                n,
            )?;
        }
        Ok(sorted)
    }
}

fn topological_dfs<G: UnweightedGraph<Node = N>, N: NodeIndex + Copy>(
    graph: &G,
    sorted: &mut Vec<N>,
    permanent_mark: &mut [bool],
    temporary_mark: &mut [bool],
    n: N,
) -> Result<(), N> {
    if permanent_mark[n.idx()] {
        return Ok(());
    }
    if temporary_mark[n.idx()] {
        return Err(n);
    }

    temporary_mark[n.idx()] = true;

    for v in graph.adjacent(n) {
        topological_dfs(graph, sorted, permanent_mark, temporary_mark, v)?;
    }

    permanent_mark[n.idx()] = true;
    sorted.push(n);

    Ok(())
}

pub trait NodeIndex {
    fn idx(&self) -> usize;
}

pub struct GridGraph<C> {
    grid: Grid<C>,
}

impl<C> GridGraph<C> {
    pub fn new(grid: Grid<C>) -> GridGraph<C> {
        GridGraph { grid }
    }
}

impl<C> UnweightedGraph for GridGraph<C>
where
    C: Copy + PartialOrd + PartialEq + Sub<Output = C> + num::Zero,
{
    type Node = Point;

    fn size(&self) -> usize {
        let dim = self.grid.dimension();
        (dim.x * dim.y).try_into().unwrap()
    }

    fn all(&self) -> impl Iterator<Item = Self::Node> {
        self.grid.iter_coordinates()
    }

    fn adjacent(&self, v: Self::Node) -> impl Iterator<Item = Self::Node> {
        self.grid.neighbours(v).into_iter().map(|(a, _)| a)
    }

    // fn are_adjacent(&self, u: Self::Node, v: Self::Node) -> Option<Self::Weight> {
    //     if u.distance2_from(v) > 1 {
    //         None
    //     } else {
    //         Some(GridGraph::weight(self.grid[u], self.grid[v]))
    //     }
    // }
}

// impl<C> GridGraph<C>
// where
//     C: Sub<Output = C>,
// {
//     fn weight(u: C, v: C) -> C {
//         v - u
//     }
// }

pub struct Search<Node> {
    pub distance: Vec<Option<usize>>,
    pub predecessor: Vec<Option<Node>>,
}

impl<T> NodeIndex for T
where
    usize: From<T>,
    T: Copy,
{
    fn idx(&self) -> usize {
        Into::into(*self)
    }
}
