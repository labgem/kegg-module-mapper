//! # Evaluate a KEGG module Boolean expression
//!
//! Given a set of KEGG orthology groups (KO) identifiers
//! identify all KEGG modules whose definition is satisfied
//!
//! The KEGG module definition uses the following symbols to express
//! the Boolean expression:
//! - '(', ')' to group sub-expressions
//! - ' ' for AND
//! - ',' for OR
//! - '-' for optional component
//! - '--' for missing optional component
//! - '+' for essential component (understood as AND in clauses)

use std::collections::HashSet;
use std::cell::RefCell;
use std::rc::Rc;

use log::debug;

use crate::module;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BooleanFormulaOperator {
    And,
    Or,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BooleanFormulaNodeKind {
    Operator(Option<BooleanFormulaOperator>),
    Literal(String),
    Option,
}

#[derive(Debug)]
pub struct BooleanFormulaNode {
    kind: BooleanFormulaNodeKind,
    children: Vec<Rc<RefCell<BooleanFormulaNode>>>,
    parent: Option<Rc<RefCell<BooleanFormulaNode>>>
}

/// Retrieve the root node by backtracking back to the parent nodes, until reaching a node with no parent
pub fn tree_root(tree: &Rc<RefCell<BooleanFormulaNode>>) -> Rc<RefCell<BooleanFormulaNode>> {
    let mut current_node = tree.clone();
    let mut borrow_current_node = current_node.borrow();
    let mut optional_parent = borrow_current_node.parent.clone();
    
    while let Some(parent) = optional_parent {
        drop(borrow_current_node);
        current_node = parent.clone();
        borrow_current_node = current_node.borrow();
        optional_parent = borrow_current_node.parent.clone();
    }
    return current_node.clone();
}

impl BooleanFormulaNode {
    pub fn new() -> Self {
        BooleanFormulaNode {
            kind: BooleanFormulaNodeKind::Operator(None), // by default, the node is a branching node, with no default operator.
            children: vec![], // an empty tree root node has zero child
            parent: None, // the root does not have any parent node.
        }
    }
}

pub fn kegg_module_expression_to_boolean_formula_tree(module_definition: &String) -> Rc<RefCell<BooleanFormulaNode>> {
    let mut root: BooleanFormulaNode = BooleanFormulaNode::new();
    root.kind = BooleanFormulaNodeKind::Operator(None);
    let mut current: Rc<RefCell<BooleanFormulaNode>> = Rc::new(RefCell::new(root));
    let mut operator: Option<BooleanFormulaOperator>;
    let mut lexer = module::lexer::Lexer::new(module_definition);
    while let Ok(token) = lexer.lex() {
        match token.token_kind {
            module::lexer::TokenKind::OpeningParenthesis => {
                // Opening a parenthesis.
                // Create a node and append it to the list of children of the previous node
                // this node will be labeled with the operator that we will find later between literals
                let mut parenthesis_node = BooleanFormulaNode::new();
                operator = None;
                parenthesis_node.kind = BooleanFormulaNodeKind::Operator(operator);
                // Add the newly created parenthesis node to the list of children of the previous node
                // Set the parenthesis node parent reference to the previous node
                parenthesis_node.parent = Some(current.clone());
                let ref_counter = Rc::new(RefCell::new(parenthesis_node));
                current.borrow_mut().children.push(ref_counter.clone());
                current = ref_counter.clone();
                debug!("Created a grouping node and updated the current node.");
            },
            module::lexer::TokenKind::ClosingParenthesis => {
                // We go back to the parent node of the parenthesis node
                let previous_node = current.clone();
                let borrowed_previous_node = previous_node.borrow();
                if let Some(parent_node) = &borrowed_previous_node.parent {
                    current = parent_node.clone();
                    let upper_node = current.clone();
                    let borrowed_upper_node = upper_node.borrow();
                    if borrowed_upper_node.kind == BooleanFormulaNodeKind::Option {
                        let upper_again_node = upper_node.clone();
                        let borrowed_upper_node = upper_again_node.borrow();
                        if let Some(upper_parent_node) = &borrowed_upper_node.parent {
                            drop(borrowed_previous_node);
                            current = upper_parent_node.clone();
                        }
                    }
                }

            },
            module::lexer::TokenKind::And => {
                operator = Some(BooleanFormulaOperator::And);
                let previous_node = current.clone();
                let mut borrowed_previous_node = previous_node.borrow_mut();
                match borrowed_previous_node.kind {
                    BooleanFormulaNodeKind::Operator(Some(BooleanFormulaOperator::And)) => {
                        // Continue.
                    },
                    BooleanFormulaNodeKind::Operator(Some(BooleanFormulaOperator::Or)) => {
                        // Here we respect the following operator precedence rule:
                        // (a OR a AND b) ≣ (a OR (a AND b))
                        let previous_literal = borrowed_previous_node.children.pop().expect("Previous parent node has an operator so it should have at least two children as literals.");
                        let mut and_node = BooleanFormulaNode::new();
                        and_node.kind = BooleanFormulaNodeKind::Operator(operator);
                        and_node.parent = Some(current);
                        and_node.children.push(previous_literal);
                        let ref_counter = Rc::new(RefCell::new(and_node));
                        borrowed_previous_node.children.push(ref_counter.clone());
                        current = ref_counter.clone();
                    },
                    BooleanFormulaNodeKind::Operator(None) => {
                        // Set the operator of previous node to AND
                        borrowed_previous_node.kind = BooleanFormulaNodeKind::Operator(Some(BooleanFormulaOperator::And));
                    },
                    BooleanFormulaNodeKind::Option => {
                        // If previous identifier was precedented by a minus '-',
                        // as the minus symbol precedence is higher than And: (a AND -b) ≣ (a AND (-b))
                        debug!("{}", module_definition);
                        panic!("We cannot have the succession of symbols '-' and ' ' ('- ')");
                    },
                    BooleanFormulaNodeKind::Literal(_) => {
                        panic!("Literal is not a proper parent node.");
                    }
                }
            },
            module::lexer::TokenKind::Or => {
                operator = Some(BooleanFormulaOperator::Or);
                let previous_node = current.clone();
                let mut borrowed_previous_node = previous_node.borrow_mut();
                match borrowed_previous_node.kind {
                    BooleanFormulaNodeKind::Operator(Some(BooleanFormulaOperator::Or)) => {
                        // Continue.
                    },
                    BooleanFormulaNodeKind::Operator(Some(BooleanFormulaOperator::And)) => {
                        // Here again, we respect the following operator precedence rule:
                        // (a OR a AND b) ≣ (a OR (a AND b))
                        // so, when a OR occurs after a AND list, we close the AND list and create a new OR list
                        // (a AND b OR d OR d) will have a AND b grouped.
                        // This time we do not remove the previous literal, or clause
                        let mut or_node = BooleanFormulaNode::new();
                        or_node.kind = BooleanFormulaNodeKind::Operator(operator);
                        or_node.parent = Some(current);
                        let ref_counter = Rc::new(RefCell::new(or_node));
                        borrowed_previous_node.children.push(ref_counter.clone());
                        current = ref_counter.clone();
                    },
                    BooleanFormulaNodeKind::Operator(None) => {
                        // Set the operator of previous node to OR
                        borrowed_previous_node.kind = BooleanFormulaNodeKind::Operator(Some(BooleanFormulaOperator::Or));
                    },
                    BooleanFormulaNodeKind::Option => {
                        // If previous identifier was precedented by a minus '-',
                        // as the minus symbol precedence is higher than And: (a AND -b) ≣ (a AND (-b))
                        panic!("We cannot have the succession of symbols - and , ('-,')");
                    },
                    BooleanFormulaNodeKind::Literal(_) => {
                        panic!("Literal is not a proper parent node.");
                    }
                }
            },
            module::lexer::TokenKind::Plus => {
                // We treat the + token as a AND, with high precedance too.
                operator = Some(BooleanFormulaOperator::And);
                let previous_node = current.clone();
                let mut borrowed_previous_node = previous_node.borrow_mut();
                match borrowed_previous_node.kind {
                    BooleanFormulaNodeKind::Operator(Some(BooleanFormulaOperator::And)) => {
                        // Continue.
                    },
                    BooleanFormulaNodeKind::Operator(Some(BooleanFormulaOperator::Or)) => {
                        // Here we respect the following operator precedence rule:
                        // (a OR a AND b) ≣ (a OR (a AND b))
                        let previous_literal = borrowed_previous_node.children.pop().expect("Previous parent node has an operator so it should have at least two children as literals.");
                        let mut and_node = BooleanFormulaNode::new();
                        and_node.kind = BooleanFormulaNodeKind::Operator(operator);
                        and_node.children.push(previous_literal);
                        and_node.parent = Some(current.clone());
                        let ref_counter = Rc::new(RefCell::new(and_node));
                        borrowed_previous_node.children.push(ref_counter.clone());
                        current = ref_counter;
                    },
                    BooleanFormulaNodeKind::Operator(None) => {
                        // Set the operator of previous node to AND
                        borrowed_previous_node.kind = BooleanFormulaNodeKind::Operator(Some(BooleanFormulaOperator::And));
                        // Continue;
                    },
                    BooleanFormulaNodeKind::Option => {
                        // If previous identifier was precedented by a minus '-',
                        // as the minus symbol precedence is higher than And: (a AND -b) ≣ (a AND (-b))
                        panic!("We cannot have the succession of symbols - and , ('-,')");
                    },
                    BooleanFormulaNodeKind::Literal(_) => {
                        panic!("Literal is not a proper parent node.");
                    }    
                }
            }
            module::lexer::TokenKind::Minus => {
                let mut option_node = BooleanFormulaNode::new();
                option_node.kind = BooleanFormulaNodeKind::Option;
                option_node.parent = Some(current.clone());
                let previous_node = current.clone();
                let mut borrowed_previous_node = previous_node.borrow_mut();
                let ref_counter = Rc::new(RefCell::new(option_node));
                borrowed_previous_node.children.push(ref_counter.clone());
                current = ref_counter.clone();
                debug!("Created an optional sub-branch");
            },
            module::lexer::TokenKind::DoubleMinus => {
                // Do nothing.
                // Missing optional are treated as neutral 'true' nodes.
            },
            module::lexer::TokenKind::ModuleIdentifier(identifier) => {
                // Add a new node for the KO identifier to the list of node
                let mut identifier_node = BooleanFormulaNode::new();
                identifier_node.kind = BooleanFormulaNodeKind::Literal(identifier);
                let previous_node = current.clone();
                let mut borrowed_previous_node = previous_node.borrow_mut();
                let ref_counter = Rc::new(RefCell::new(identifier_node));
                borrowed_previous_node.children.push(ref_counter);
                // We do not update the current node, as identifier nodes are leaf nodes with no further children.

                // If the direct previous node parent is a minus '-', we move back to the parent of the minus node
                if let Some(parent_node) = &borrowed_previous_node.parent {
                    current = parent_node.clone();
                    let upper_node = current.clone();
                    let borrowed_upper_node = upper_node.borrow();
                    if borrowed_upper_node.kind == BooleanFormulaNodeKind::Option {
                        let upper_again_node = upper_node.clone();
                        let borrowed_upper_node = upper_again_node.borrow();
                        if let Some(upper_parent_node) = &borrowed_upper_node.parent {
                            drop(borrowed_previous_node);
                            current = upper_parent_node.clone();
                        }
                    }
                }
            },
            module::lexer::TokenKind::EndOfFile => {
                // Do nothing. End of token stream.
                break;
            }
           }
        }
        tree_root(&current)
}

pub fn evaluate_boolean_formula_tree(ko_set: &HashSet<String>, tree: &Rc<RefCell<BooleanFormulaNode>>) -> bool {
    let tree = tree.borrow();
    let kind = &tree.kind;
    match kind {
        BooleanFormulaNodeKind::Literal(identifier) => {
            return ko_set.contains(identifier);
        },
        BooleanFormulaNodeKind::Operator(Some(BooleanFormulaOperator::Or)) => {
            for branch in &tree.children {
                if evaluate_boolean_formula_tree(ko_set, &branch) {
                    return true;
                }
            } 
            return false;
        },
        BooleanFormulaNodeKind::Operator(Some(BooleanFormulaOperator::And)) => {
            for branch in &tree.children {
                if !evaluate_boolean_formula_tree(ko_set, &branch) {
                    return false;
                }
            } 
            return true;
        },
        BooleanFormulaNodeKind::Operator(None) => {
            // When no operator is defined, we consider it to be either the root node,
            // or implicitely a AND clause.
            for branch in &tree.children {
                if !evaluate_boolean_formula_tree(ko_set, &branch) {
                    return false;
                }
            } 
            return true;
        }
        BooleanFormulaNodeKind::Option => {
            return true
        }
    }
}

pub fn match_kegg_module(ko_set: &HashSet<String>, module_definition: &String) -> bool {
    let tree = kegg_module_expression_to_boolean_formula_tree(module_definition);
    let evaluation = evaluate_boolean_formula_tree(ko_set, &tree);
    return evaluation;
}

pub fn hashset_string(data: &[String]) -> HashSet<String> {
    HashSet::from_iter(data.iter().cloned())    
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_single() {

        let module_definition = "K1".to_string();
        let ko_list: Vec<String> = vec!["K1".to_string(), "K2".to_string()];
        let ko_set: HashSet<String> = hashset_string(&ko_list);
        let result = match_kegg_module(&ko_set, &module_definition);
        assert!(result);
    }


    #[test]
    fn test_and() {

        let module_definition = "K1 K2".to_string();
        let ko_list: Vec<String> = vec!["K1".to_string(), "K2".to_string()];
        let ko_set: HashSet<String> = hashset_string(&ko_list);
        let result = match_kegg_module(&ko_set, &module_definition);
        assert!(result);
    }

    #[test]
    fn test_not_and() {
        let module_definition = "K1 K2".to_string();
        let ko_list: Vec<String> = vec!["Kother".to_string(), "K2".to_string()];
        let ko_set: HashSet<String> = hashset_string(&ko_list);
        let result = match_kegg_module(&ko_set, &module_definition);
        assert!(!result);
    }
    
    #[test]
    fn test_or() {
        let module_definition = "K1,K2".to_string();
        let ko_list: Vec<String> = vec!["K2".to_string()];
        let ko_set: HashSet<String> = hashset_string(&ko_list);
        let result = match_kegg_module(&ko_set, &module_definition);
        assert!(result);
    }


    #[test]
    fn test_simple() {
        let module_definition = "(K00844,K12407) (K01810,K06859,K13810) (K00850,K16370) K00918".to_string();
        let ko_list: Vec<String> = vec!["K00844".to_string(), "K01810".to_string(), "K00850".to_string(), "K00918".to_string()];
        let ko_set: HashSet<String> = hashset_string(&ko_list);
        let result = match_kegg_module(&ko_set, &module_definition);
        assert!(result);
    }

    #[test]
    fn test_missing_optional() {
        let module_definition = "--".to_string();
        let ko_set = HashSet::new();
        let result = match_kegg_module(&ko_set, &module_definition);
        assert!(result);
    }

    #[test]
    fn test_minus_parenthesis() {
        let module_definition = "-(K01,K02)".to_string();
        let ko_set = HashSet::new();
        let result = match_kegg_module(&ko_set, &module_definition);
        assert!(result);
    }

    #[test]
    fn test_simple_essential_component() {
        let module_definition = "(K01+K02) K03".to_string();
        let ko_list: Vec<String> = vec![
            "K01".to_string(),
            "K02".to_string(),
            "K03".to_string(),
        ];
        let ko_set: HashSet<String> = hashset_string(&ko_list);
        let result = match_kegg_module(&ko_set, &module_definition);
        assert!(result);
    }

    #[test]
    fn test_essential_component() {
        // M00009 Citrate cycle (TCA cycle, Krebs cycle)
        let module_definition = "(K01647,K05942,K01659)
(K01681,K27802,K01682)
(K00031,K00030)
((K00164+K00658,K01616)+K00382,K00174+K00175-K00177-K00176)
(K01902+K01903,K01899+K01900,K18118)
(K00234+K00235+K00236+(K00237,K25801),K00239+K00240+K00241-(K00242,K18859,K18860),K00244+K00245+K00246-K00247)
(K01676,K01679,K01677+K01678)
(K00026,K00025,K00024,K00116)".to_string();
        let ko_list: Vec<String> = vec![
            // First line: (K01647,K05942,K01659
            "K01647".to_string(),
            // Second line: (K01681,K27802,K01682)
            "K27802".to_string(),
            // Third line: (K00031,K00030)
            "K00030".to_string(),
            // Fourth line: ((K00164+K00658,K01616)+K00382,K00174+K00175-K00177-K00176)
            "K00164".to_string(),
            "K00658".to_string(),
            "K00382".to_string(),
            // Fifth line: (K01902+K01903,K01899+K01900,K18118)
            "K01902".to_string(),
            "K01903".to_string(),
            // Sixth line: (K00234+K00235+K00236+(K00237,K25801),K00239+K00240+K00241-(K00242,K18859,K18860),K00244+K00245+K00246-K00247)
            "K00239".to_string(),
            "K00240".to_string(),
            "K00241".to_string(),
            // Seventh line: (K01676,K01679,K01677+K01678)
            "K01679".to_string(),
            // Eigth line: (K00026,K00025,K00024,K00116)
            "K00024".to_string()
        ];
        let ko_set = hashset_string(&ko_list);
        let result = match_kegg_module(&ko_set, &module_definition);
        assert!(result);
    }

    #[test]
    fn test_optional_nested() {
        
    }
}
