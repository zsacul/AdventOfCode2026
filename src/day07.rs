use std::collections::{HashMap,HashSet};
use std::ops::Div;
use super::vec2::Vec2;
use super::tools;
use good_lp::solvers::highs::highs;
use good_lp::{Constraint,  Solution, SolverModel, Variable,variable, variables};


#[derive(Debug,Clone)]
enum Location 
{
    At(Vec2),
    From(Vec2,String),
    Between(String,String),
    Unknown,
}

#[derive(Clone,Debug)]
struct Node
{
    conn : Location,
    pos  : Vec2,    
    known: bool,
}

impl Node {
    fn new(line:String)->Self
    {
        Node 
        {
            conn  : Self::get_location(line),
            pos   : Vec2::new(0,0),
            known : false,
        }
    }

    fn empty()->Self
    {
        Node 
        {
            conn  : Location::Unknown,
            pos   : Vec2::new(0,0),
            known : false,
        }
    }

    fn get_location(line:String)->Location
    {
        match line
        {
            x if x.starts_with("at ")   =>{ let v = tools::split_to_string(x.as_str(),"at ");
                                                let p = Self::get_pos(&v[1]);
                                                Location::At(p) },
            x if x.contains(" from ")   =>{ let v = tools::split_to_string(x.as_str()," from ");
                                                let p = Self::get_pos(&v[0]);
                                                Location::From(p,v[1].clone()) },
            x if x.contains("between ") =>{ let v = tools::split_to_string(x.as_str(),"between ");
                                            let b = tools::split_to_string(v[1].as_str()," and ");
                                                Location::Between(b[0].clone(),b[1].clone()) },
            _                           =>  panic!("unknonwn!={line}"),            
        }
    }

    fn get_pos(l:&str)->Vec2
    {
        let v = tools::split_to_string(l,",");       
        Vec2::new(v[0].parse::<i64>().unwrap(),
                  v[1].parse::<i64>().unwrap())
    } 
}

struct Solve
{
     graph : HashMap<String,Node>,
     rules : Vec<(String,Location)>,
}

impl Solve 
{
    fn new(data:&[String])->Self
    {
        let mut res = Solve 
        {
            graph : HashMap::new(),
            rules : Vec::new()
        };

        for line in data.iter()
        {
            let v = tools::split_to_string(line.as_str()," is ");
    
            res.graph.insert(v[0].to_string(), Node::new(v[1].clone()));
            res.rules.push((v[0].to_string(), Node::get_location(v[1].clone())));
        };

        res
    }

    fn get_node(&mut self,node:&String)->&Node
    {   
        if self.graph.get_mut(node).is_none()     
        {
            println!("uknown node:{}",node);
            self.graph.insert(node.clone(),Node::empty());
        }
        self.graph.get_mut(node).unwrap()
    }

    fn set_pos(&mut self,n:&String,pos:Vec2)
    {
        let n = self.graph.get_mut(n).unwrap();
        n.pos   = pos;
        n.known = true;
    }

    fn get_pos(&self,n:&String)->Vec2
    {
        self.graph.get(n).unwrap().pos
    }

    fn solved(&mut self,node:&String)->bool
    {
        self.get_node(node).known
    }

    fn resolve(&mut self,node:&String)->Vec2
    {
        match self.get_node(node).conn.clone()
        {
            Location::At(pos)       =>{ self.set_pos(node,pos); },
            Location::From(delta,a) =>{ 
                                        let pos_a = self.resolve(&a); 
                                        if self.solved(&a) && !self.solved(node)
                                        {
                                            let pos = pos_a.addv(delta); 
                                            self.set_pos(node,pos);
                                        }
                                        
                                        if self.solved(node) && !self.solved(&a)
                                        {
                                            //x = a+delta
                                            //a = x-delta
                                            let pos_a = self.get_pos(node).subv(delta);
                                            self.set_pos(&a,pos_a);
                                        }
                                      },
            Location::Between(a,b)  =>{ 
                                        let pos_a = self.resolve(&a);
                                        let pos_b = self.resolve(&b);
                                        
                                        if !self.solved(node) && self.solved(&a) && self.solved(&b)
                                        {
                                            let pos = pos_a.addv(pos_b).div(2);
                                            self.set_pos(node,pos);
                                        }
                                        
                                        if self.solved(node) && self.solved(&a) && !self.solved(&b) 
                                        {
                                            //x = (a + b)/2
                                            //b = 2x-a
                                            let b_pos = self.get_pos(node).mul(2).subv(pos_a);
                                            self.set_pos(&b,b_pos);
                                        }
                                        
                                        if self.solved(node) && !self.solved(&a) && self.solved(&b) 
                                        {
                                            //x = (a + b)/2
                                            //a = 2x-b
                                            let a_pos = self.get_pos(node).mul(2).subv(pos_b);
                                            self.set_pos(&a,a_pos);
                                        }
                                      },
            Location::Unknown       =>{},
        }
        
        self.graph.get(node).unwrap().pos
    }

    fn count1(&mut self)->Vec2
    {
        self.resolve(&"SHOVEL".to_string())
    }

    fn count2(&mut self)->Vec2
    {
       self.lp_solver("X".to_string())
    }

    fn lp_solver(&mut self,node:String)->Vec2
    {
        let mut vars = variables!();          
        let mut names: HashSet<String> = HashSet::new();
                
        for (n, loc) in &self.rules
        {
            names.insert(n.to_string());
            
            match loc
            {
                Location::From(_, a)    => { names.insert(a.to_string()); }, 
                Location::Between(a, b) => { 
                                             names.insert(a.to_string());
                                             names.insert(b.to_string());
                                           },
                _                       => {},
            }
        }
        //names.sort();
        //names.dedup();

        let mut vx: HashMap<String, Variable> = HashMap::new();
        let mut vy: HashMap<String, Variable> = HashMap::new();

        for n in &names
        {
            vx.insert(n.clone(), vars.add(variable()));
            vy.insert(n.clone(), vars.add(variable()));          
        }        
        
        type Exp = good_lp::Expression;       
        let mut cons: Vec<Constraint> = Vec::new();

           
        for (n, loc) in &self.rules
        {
            match loc
            {
                Location::At(pos)       => { cons.push(Exp::from(vx[n]).eq(pos.x as f64));
                                             cons.push(Exp::from(vy[n]).eq(pos.y as f64)); },
                Location::From(delta,a) => { cons.push(Exp::from(vx[n]).eq(vx[a] + delta.x as f64));
                                             cons.push(Exp::from(vy[n]).eq(vy[a] + delta.y as f64));  },
                Location::Between(a,b)  => { cons.push(Exp::from(vx[n]).eq( (vx[a] + vx[b]).div(2)));
                                             cons.push(Exp::from(vy[n]).eq( (vy[a] + vy[b]).div(2))); },
                _                       => {},
            }
        }

        let mut px = vars.clone().minimise(Exp::from(vx[&node])).using(highs);
        let mut py = vars.clone().minimise(Exp::from(vy[&node])).using(highs);

        for c in &cons 
        { 
            px = px.with(c.clone());
            py = py.with(c.clone());
        }

        let res_x = px.solve().unwrap().value(vx[&node]);
        let res_y = py.solve().unwrap().value(vy[&node]);

        Vec2::new( res_x.round() as i64,
                   res_y.round() as i64 )
    }
   
}

pub fn part1(data:&[String])->String
{
    Solve::new(data).count1().as_string()
}

pub fn part2(data:&[String])->String
{  
    Solve::new(data).count2().as_string()
}

#[allow(unused)]
pub fn solve(data:&[String])
{    
    println!("Day7");
    println!("part1: {}",part1(data));
    println!("part2: {}",part2(data));
}

#[test]
fn test1_1()
{
    let v = vec![
        "A is at 10606,13707".to_string(),
        "B is +17,-161 from A".to_string(),
        "C is -91,+60 from D".to_string(),
        "E is at 10379,13888".to_string(),
        "G is +0,-0 from H".to_string(),
        "SHOVEL is between F and C".to_string(),
        "F is at 9960,13817".to_string(),
        "D is between E and B".to_string(),
    ];

    assert_eq!(part1(&v),"10185,13797");
}
