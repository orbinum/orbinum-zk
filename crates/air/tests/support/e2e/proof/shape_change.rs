//! `ShapeChange`: one change of a proof's shape, by name.

use orbinum_zk_air::config::Proof;

pub type ShapeChange = (&'static str, fn(&mut Proof));
