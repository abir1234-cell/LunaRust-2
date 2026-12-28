pub mod framegen;
pub mod generic;

use crate::core::module::Module;

pub fn register_all(list: &mut Vec<Box<dyn Module>>) {
    generic::register_all(list);
    framegen::register_all(list);
}
