use crate::ast::{Expr, Type};
use std::collections::{HashMap, HashSet};

pub struct TypeChecker { pub enforce_tco: bool }

impl TypeChecker {
    pub fn new(enforce_tco: bool) -> Self { TypeChecker { enforce_tco } }

    pub fn check(&self, mut env: HashMap<String, Type>, expr: &mut Expr, is_tail: bool) -> Result<(Type, HashSet<String>), String> {
        match expr {
            Expr::IntLiteral(_) => Ok((Type::Int, HashSet::new())),
            Expr::FloatLiteral(_) => Ok((Type::Float, HashSet::new())),
            Expr::Var(name) => {
                if let Some(t) = env.get(name) {
                    let mut used = HashSet::new();
                    used.insert(name.clone());
                    Ok((t.clone(), used))
                } else { Err(format!("Unbound: {}", name)) }
            }
            Expr::Add(l, r) | Expr::Sub(l, r) | Expr::Mul(l, r) | Expr::Div(l, r) => {
                let (_, lu) = self.check(env.clone(), l, false)?;
                let (_, ru) = self.check(env.clone(), r, false)?;
                
                let literals = if let (Expr::IntLiteral(av), Expr::IntLiteral(bv)) = (&**l, &**r) {
                    Some((*av, *bv))
                } else { None };

                if let Some((av, bv)) = literals {
                    let result = match expr {
                        Expr::Add(_, _) => av + bv,
                        Expr::Sub(_, _) => av - bv,
                        Expr::Mul(_, _) => av * bv,
                        Expr::Div(_, _) => if bv != 0 { av / bv } else { return Err("Div by zero".into()) },
                        _ => unreachable!(),
                    };
                    *expr = Expr::IntLiteral(result);
                    Ok((Type::Int, HashSet::new()))
                } else {
                    if !lu.is_disjoint(&ru) { return Err("Linearity violation in Math".into()); }
                    let mut used = lu; used.extend(ru);
                    Ok((Type::Int, used))
                }
            }
            Expr::Lambda { param, param_type, body } => {
                // SCOPE FIX: Add the parameter to the environment for the body
                env.insert(param.clone(), param_type.clone());
                self.check(env, body, true)
            }
            Expr::App { func, arg, tail_position } => {
                *tail_position = is_tail;
                let (ft, fu) = self.check(env.clone(), func, false)?;
                let (_, au) = self.check(env.clone(), arg, false)?;
                match ft {
                    Type::Func(_, ret) => { let mut u = fu; u.extend(au); Ok((*ret, u)) }
                    _ => Ok((Type::Any, fu)),
                }
            }
            Expr::Match { expr: sc, l_var, l_body, r_var, r_body } => {
                let (_, su) = self.check(env.clone(), sc, false)?;
                
                let mut l_env = env.clone();
                l_env.insert(l_var.clone(), Type::Any); // Match variable scope
                let (lt, lu) = self.check(l_env, l_body, is_tail)?;
                
                let mut r_env = env.clone();
                r_env.insert(r_var.clone(), Type::Any); // Match variable scope
                let (_, ru) = self.check(r_env, r_body, is_tail)?;
                
                let mut u = su; u.extend(lu); u.extend(ru);
                Ok((lt, u))
            }
            Expr::LetRec { var, val, body } => {
                let mut rec_env = env.clone();
                rec_env.insert(var.clone(), Type::Any);
                self.check(rec_env.clone(), val, false)?;
                self.check(rec_env, body, is_tail)
            }
            Expr::Unpack { a, b, pair, body } => {
                let (_, pu) = self.check(env.clone(), pair, false)?;
                let mut b_env = env.clone();
                b_env.insert(a.clone(), Type::Any);
                b_env.insert(b.clone(), Type::Any);
                let (bt, bu) = self.check(b_env, body, is_tail)?;
                let mut u = pu; u.extend(bu);
                Ok((bt, u))
            }
            _ => Ok((Type::Any, HashSet::new())),
        }
    }
}