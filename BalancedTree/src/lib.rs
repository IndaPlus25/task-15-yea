// The five rules of a RedBlackTree according to wikipedia:
// 1. Every node is either red or black ✅
// 2. All null nodes are considered black ✅
// 3. A red node does not have a red child ✅
// 4. Every path from any given node to any of it's 
// leaf nodes goes through the same number of black nodes ✅
// 5. if a node N has exactly one child, the child must be red. ✅
// The last rule can be that the root is always black, wikipedia states
// that the fifth rule they used is a consequence of rule 4, as it is not possible otherwise

// Struct that only holds the first node, as well as all of the functions
pub struct RedBlackTree<T> {
    root: Option<Box<Node<T>>>,
}

// the struct that connects all of the values in the tree together
struct Node<T> {
    left: Option<Box<Node<T>>>, // Can't hold itself due to infinite size, have to put it in a box
    right: Option<Box<Node<T>>>, // also put it in an option, None will be a nil (leaf)
    is_red: bool,
    value: T, // Generic value, works for anything with the trait Ord, can be ordered
}

impl<T> Node<T> {
    fn new(value: T) -> Option<Box<Self>> {
        // Constructor, a node is made with 0 children and is always red, gets fixed afterwards if there is a problem
        Some(Box::new(Node { left: None, right: None, is_red: true, value }))   
    }
}

impl<T: Ord + Clone> RedBlackTree<T> {
    // Constructor, is made empty because the node structure isn't public, you can't make a node before the tree.
    pub fn new() -> Self {
        RedBlackTree {root: None}
    }

    // The calling function to start the recursive process of inserting a node into the tree
    pub fn insert(&mut self, value: T) {
        // take ownership of root from RedBlackTree so you there is no rust problems, give it back after everything is done
        let root = self.root.take();

        // Start the recursion
        self.root = Some(insert_continue(value, root));

        // Turn the root black, as that is (potentially?) 1 of the 5 rules of a redblacktree
        self.root.as_mut().unwrap().is_red = false;
    }

    pub fn collect_in_order(&self, collected: &mut Vec<T>) {
        traverse(&self.root, collected);
    }

    fn is_valid_red_black(&self) -> bool {
        let Some(root) = self.root.as_ref() else {return true};

        // rule "5", root must be black
        if root.is_red {
            return false;
        }

        // start recursive checks
        check_properties(Some(root)).is_some()
    }
}

fn check_properties<T>(node: Option<&Box<Node<T>>>) -> Option<usize>{
    // rule 2, nulls are considered black, height 1
    let Some(n) = node else {return Some(1)};

    // rule 3, a red node can't have red children
    if n.is_red && (is_red(&n.left) || is_red(&n.right)) {
        return None;
    }

    // recursively check children
    let left_black_height = check_properties(n.left.as_ref());
    let right_black_height = check_properties(n.right.as_ref());

    // rule 4-5, every path from any given node to any of it's leaf nodes
    // goes through the same number of black nodes
    match (left_black_height, right_black_height) {
        (Some(lheight), Some(rheight)) if lheight == rheight => 
            // add +1 to height if current node is black
            Some(lheight + if !n.is_red {1} else {0}),
        // return None (false) if any rule is broken    
        _ => None,
    }
}

// Goes down the tree and checks every node and makes a vector with all numbers in order, left to right
fn traverse<T: Clone> (node: &Option<Box<Node<T>>>, collected: &mut Vec<T>) {
    if let Some(n) = node {
        // in redblacktree, the size order is left < parent < right, so take in that order
        traverse(&n.left, collected);
        collected.push(n.value.clone());
        traverse(&n.right, collected);
    }
}

// The rest of the recursive insert function, it can be viewed as a parent node waiting to be handed back results from their child node to know what to do
fn insert_continue<T: Ord> (value: T, node: Option<Box<Node<T>>>) -> Box<Node<T>> {
    // If the child node is empty, make a new node with the value here and return it
    // Otherwise, continue checking where to go down the tree
    let mut node = match node {
        None => return Node::new(value).unwrap(),
        Some(n) => n,
    };

    // If the value inserted is less than the current node, go left, otherwise, go right
    if value <= node.value {
        node.left = Some(insert_continue(value, node.left.take()));
    } else {
        node.right = Some(insert_continue(value, node.right.take()));
    }

    // Now to fix all of the problems the insertion has caused
    // if the right child is red and left is black, rotate left
    if is_red(&node.right) && !is_red(&node.left){
        node = rotate_left(node);
    }

    // if the left child and it's left child is red, rotate right
    if is_red(&node.left) && is_red(&node.left.as_ref().unwrap().left){
        node = rotate_right(node);
    }

    // If both children are red, flip the colors of the current node and it's children
    if is_red(&node.right) && is_red(&node.left){
        flip_colors(&mut node);
    }
    
    node
}

// Rotating and flipping colors are standard ways to fix problems that arise when
// changing a redblacktree, because those problems can usually be categorised
// into a few specific scenarios, and if you can handle each scenario
// a recursive function can naturally fix an entire redblacktree one step at a time

// Rotating left in a redblacktree is making the right child of the input node the parent, and making the parent a left child
// of the previously right child node, also making the right childs left child the new right child of the input node
fn rotate_left<T> (mut node: Box<Node<T>>) -> Box<Node<T>>{
    // Take the nodes right child
    let mut x = node.right.take().expect("Cannot rotate left without right child");

    // Make the nodes right child the right childs left child
    node.right = x.left.take();

    // Make the right child have the same color as the node and turn the node red
    x.is_red = node.is_red;
    node.is_red = true;

    // make the right childs left node the node
    x.left = Some(node);

    x
}

// Rotating right in a redblacktree is making the left child of the input node the parent, and making the parent a right child
// of the previously left child node, also making the left childs right child the new left child of the input node
fn rotate_right<T> (mut node: Box<Node<T>>) -> Box<Node<T>>{
    // Take the nodes left child
    let mut x = node.left.take().expect("Cannot rotate right without left child");

    // Make the nodes left child the left childs right child
    node.left = x.right.take();

    // Make the right child have the same color as the node and turn the node red
    x.is_red = node.is_red;
    node.is_red = true;

    x.right = Some(node);

    x
}

// Flips the colors of the parent and it's children
fn flip_colors<T> (node: &mut Box<Node<T>>) {
    node.is_red = !node.is_red;
    // if it has a left child, flip it's color
    if let Some(left) = node.left.as_mut()  {
        left.is_red = !left.is_red;
    }

    // if it has a right child, flip it's color
    if let Some(right) = node.right.as_mut()  {
        right.is_red = !right.is_red;
    }
}

// Function to make it less hard on the eyes in other functions, other you would need
// to write node.as_mut().unwrap().is_red every time to access the color
fn is_red<T> (node: &Option<Box<Node<T>>>) -> bool {
    match node {
        Some(n) => n.is_red,
        None => false,
    }
}

// Tests
#[cfg(test)]
mod tests {
    use super::*;
    #[test] 

    // Test to see if the structure orders the numbers correctly
    fn test_insertion_order() {
        let mut tree = RedBlackTree::<i32>::new();

        let values = vec![10,5,15,3,7,12,3,20];

        for v in values {
            tree.insert(v);
        }

        let mut result = Vec::new();
        tree.collect_in_order(&mut result);
        // Proves all numbers are in order
        assert_eq!(result, vec![3, 3, 5, 7, 10, 12, 15, 20], "Not correctly ordered");
    }

    // Tests if the structure follows all the rules of a redblacktree
    #[test]
    fn test_red_black_rules() {
        let mut tree = RedBlackTree::<i32>::new();

        let values = vec![1,2,3,4,5,6,7,8,9,10];

        for v in values {
            tree.insert(v);
        }

        // Proves it follows all the rules, for further clarification check is_valid_red_black()
        assert!(tree.is_valid_red_black(), "Red black tree rules not followed")
    }
}