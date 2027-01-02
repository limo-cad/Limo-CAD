//! Fenris 0.0.33 passes the nearest-neighbor query by reference.
//! Keep its call site intact while using the upstream tree for all geometry.

pub use upstream::{primitives, Envelope, Point, PointDistance, RTreeObject, AABB};

#[derive(Clone, Debug)]
pub struct RTree<T: RTreeObject>(upstream::RTree<T>);

impl<T: PointDistance> RTree<T> {
    pub fn bulk_load(elements: Vec<T>) -> Self {
        Self(upstream::RTree::bulk_load(elements))
    }

    pub fn nearest_neighbor_iter(
        &self,
        point: &<T::Envelope as Envelope>::Point,
    ) -> impl Iterator<Item = &T> {
        self.0.nearest_neighbor_iter(point.clone())
    }
}
