use std::fmt;

use ring::digest::{SHA256,digest};

struct MKTree{
    root: Option<Box<MKTreeNode>>,
}

impl MKTree {
    fn new() -> Self {
        return MKTree { root: None };
    }
}

impl MKTree {
    fn pretty_print(&self) {
        self.traverse(&self.root)
    }
    fn traverse(&self, node: &Option<Box<MKTreeNode>>) {
        if let Some(actual_node) = &node {
            println!("{:#?}",actual_node.hash);
            self.traverse(&actual_node.left);
            self.traverse(&actual_node.right);
        }
    }
}

#[derive(Copy,Clone,PartialEq,Eq)]
pub struct Hash ([u8;32]);

impl fmt::Debug for Hash {
  fn fmt(&self,f:&mut fmt::Formatter)->fmt::Result{
       for byte in &self.0{
         write!(f,"{:02x}",byte)?;
       }
       Ok(())
  }
}




fn hashFn(value:&[u8])->[u8;32]{
    let hashed = digest(&SHA256,value);
    return hashed.as_ref().try_into().unwrap();
}

#[derive(Debug)]
struct MKTreeNode {
    hash:Hash,
    left: Option<Box<MKTreeNode>>,
    right: Option<Box<MKTreeNode>>,
}

impl MKTreeNode {
    fn new(value: &[u8]) -> Self { 
        let hash = hashFn(value);
        return MKTreeNode {
            hash:Hash(hash),
            left: None,
            right: None,
        };
    }
}

fn main() {
    let mut tree: MKTree = MKTree::new();
    let mut node1 = MKTreeNode::new(b"hello world");
    let node2 = MKTreeNode::new(b"cool baby");
    node1.right = Some(Box::new(node2));
    tree.root = Some(Box::new(node1));

    tree.pretty_print();
}
