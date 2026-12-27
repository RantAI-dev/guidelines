//! Projects: named containers a tenant keeps its work in.

mod routes;
mod store;
#[cfg(test)]
mod tests;
mod types;

pub use routes::router;
