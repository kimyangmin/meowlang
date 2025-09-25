use crate::parser::ASTNode;
use std::collections::HashMap;

pub fn run(ast: Vec<ASTNode>) {
    let mut vars: HashMap<String, String> = HashMap::new();

    for node in ast {
        match node {
            ASTNode::VarString(name, val) => {
                vars.insert(name, val);
            }
            ASTNode::VarNumber(name, val) => {
                vars.insert(name, val.to_string());
            }
            ASTNode::PrintExpr(expr) => {
                if let Some(v) = vars.get(&expr) {
                    println!("{}", v);
                } else {
                    println!("{}", expr);
                }
            }
            ASTNode::IfStmt(var, op, val, block) => {
                if let Some(v) = vars.get(&var) {
                    if let Ok(num) = v.parse::<i64>() {
                        let cond_val = val.parse::<i64>().unwrap_or(0);
                        let cond = match op.as_str() {
                            ">" => num > cond_val,
                            "<" => num < cond_val,
                            "==" => num == cond_val,
                            "!=" => num != cond_val,
                            _ => false,
                        };
                        if cond {
                            run(block);
                        }
                    }
                }
            }
        }
    }
}