use std::collections::HashMap;
use super::vec2::Vec2;
use super::tools;
use good_lp::solvers::highs::highs;
use good_lp::{Constraint, Expression, Solution, SolverModel, Variable,variable, variables};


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

    fn get_pos(l:&String)->Vec2
    {
        let v = tools::split_to_string(l.as_str(),",");
        
        let res = Vec2::new(v[0].parse::<i64>().unwrap(),v[1].parse::<i64>().unwrap());
//        println!("{l} = {},{}",res.x,res.y);
        res
    } 
}

struct Solve
{
     graph : HashMap<String,Node>,
}

impl Solve 
{
    fn new(data:&[String])->Self
    {
        let graph = HashMap::new();

        let mut res = Solve 
        {
            graph,            
        };

        for line in data.iter()
        {
            let v = tools::split_to_string(line.as_str()," is ");
  
            res.graph.insert(v[0].to_string(), Node::new(v[1].clone()));

//            let l   = line.split("-").collect::<Vec<&str>>();
//            let ida = l[0].parse::<usize>().unwrap();
//            let ids = l[1].split(',')
//                          .map(|n| n.parse::<usize>().unwrap())
//                          .collect::<Vec<usize>>();
//
//            //graph.insert(find_id(l[0], &mut mapping), Node::new(&ids));
//            for id in ids
//            {
//                res.add_connection(ida,id);
//                res.add_connection(id ,ida);
//            }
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
        let mut con = Location::At(Vec2::new(0,0));

        {
            let n = self.get_node(node);
            if n.known
            {
                //return n.pos;
            }

            //if n.stat
            {
                //return n.pos;
            }
            con = n.conn.clone();
        }

        match con
        {
            Location::At(pos)       =>{ self.set_pos(node,pos); },
            Location::From(delta,a) =>{ 
                                        let pos_a = self.resolve(&a); 
                                        if self.solved(&a) && !self.solved(&node)
                                        {
                                            let pos = pos_a.addv(delta); 
                                            self.set_pos(node,pos);
                                        }
                                        
                                        if self.solved(&node) && !self.solved(&a)
                                        {
                                            //x = a+delta
                                            //a = x-delta
                                            let pos_a = self.get_pos(&node).subv(delta);
                                            self.set_pos(&a,pos_a);
                                        }
                                      },
            Location::Between(a,b)  =>{ 
                                        let pos_a = self.resolve(&a);
                                        let pos_b = self.resolve(&b);
                                        
                                        if !self.solved(&node) && self.solved(&a) && self.solved(&b)
                                        {
                                            let pos = pos_a.addv(pos_b).div(2);
                                            self.set_pos(node,pos);
                                        }
                                        
                                        if self.solved(&node) && self.solved(&a) && !self.solved(&b) 
                                        {
                                            //x = (a + b)/2
                                            //b = 2x-a
                                            let b_pos = self.get_pos(&node).mul(2).subv(pos_a);
                                            self.set_pos(&b,b_pos);
                                        }
                                        
                                        if self.solved(&node) && !self.solved(&a) && self.solved(&b) 
                                        {
                                            //x = (a + b)/2
                                            //a = 2x-b
                                            let a_pos = self.get_pos(&node).mul(2).subv(pos_b);
                                            self.set_pos(&a,a_pos);
                                        }
                                      },
            Location::Unknown       =>{},
        }
        
        self.graph.get(node).unwrap().pos
        //self.get_node(node).pos
    }

    fn count1(&mut self)->Vec2
    {
       // println!("{:#?}",self.graph);
        self.resolve(&"SHOVEL".to_string())
    }

    fn get_all_names(&mut self)->Vec<String>
    {
        // println!("{:#?}",self.graph);
        let mut names:Vec<String> = self.graph.keys()
                                        .clone()
                                        .map(|a| a.to_string())
                                        .collect();

        let nam1 : Vec<String>= 
        self.graph
            .values()
            .filter(  |n| if let Location::Between(_,_) = n.conn.clone() {true} else {false} )
            .map(|n| if let Location::Between(a,_) = n.conn.clone() { a } else {"".to_string()})
            .collect();

        let nam2 : Vec<String>= 
        self.graph
            .values()
            .filter(  |n| if let Location::Between(_,_) = n.conn.clone() {true} else {false} )
            .map(|n| if let Location::Between(_,b) = n.conn.clone() { b } else {"".to_string()})
            .collect();

        for n1 in nam1
        {
            if !names.contains(&n1) { names.push(n1); }
        }
        for n2 in nam2
        {
            if !names.contains(&n2) { names.push(n2); }
        }

        names
    }

    fn count2(&mut self)->Vec2
    {
       let mut names:Vec<String> = self.get_all_names();

        //println!("{:?}",nam);

        //self.resolve(&"SHOVEL".to_string());
        self.resolve(&"SHOVEL".to_string());

        for _i in 0..10000
        {
            for n in names.iter()
            {
                if n!="X"
                {
                    self.resolve(&n.to_string());
                }
            }
        }

       //println!("{:#?}",self.get_node(&"X".to_string()).clone());
       //self.get_node(&"X".to_string()).pos

       self.lp_solver("X".to_string())
       //GPFN is between SPG and X
    }

    fn get_x(&self,n:String)->String
    {
        format!("{}x",n)
    }

    fn get_y(&self,n:String)->String
    {
        format!("{}y",n)
    }


    fn lp_solver(&mut self,node:String)-> Vec2
    {
        let mut names:Vec<String> = self.get_all_names();
        let mut vars = variables!();

        let mut v: HashMap<String, Variable> = HashMap::new();

        for i in 0..names.len() 
        {
            let name  = names[i].to_string();
            let namex = format!("{}x",name);
            let namey = format!("{}y",name);
           // println!("{namex} {namey}");
            v.insert(namex, vars.add(variable()));
            v.insert(namey, vars.add(variable()));          
        }
        
        type Exp = good_lp::Expression;       
        //let mut problem = vars.maximise(Expression::from(0.0)).using(highs);
        // zamiast stałej 0:
        let mut problem = vars.maximise(Exp::from(v["Xx"])).using(highs);

        for i in 0..names.len() 
        {
            let name  = names[i].to_string();
            let namex = format!("{}x",name);
            let namey = format!("{}y",name);

            let n = self.get_node(&name);
           

            if n.known
            {
                problem = problem.with(Exp::from(v[&namex]).eq(n.pos.x as f64));
                problem = problem.with(Exp::from(v[&namey]).eq(n.pos.y as f64));
            }  
            else
            {
                match n.conn.clone()
                {
                    Location::At(pos) => 
                    {
                        problem = problem.with(Exp::from(v[&namex]).eq(pos.x as f64));
                        problem = problem.with(Exp::from(v[&namey]).eq(pos.y as f64));
                    },
                    Location::From(delta,a) => 
                    {
                        problem = problem.with(Exp::from(v[&namex]).eq(v[&self.get_x(a.to_string())] + delta.x as f64));
                        problem = problem.with(Exp::from(v[&namey]).eq(v[&self.get_y(a.to_string())] + delta.y as f64));
                    },                           
                    Location::Between(a,b)  => 
                    {
                        problem = problem.with(Exp::from(v[&namex]).eq( (v[&self.get_x(a.to_string())] + v[&self.get_x(b.to_string())])/2.0f64));
                        problem = problem.with(Exp::from(v[&namey]).eq( (v[&self.get_y(a.to_string())] + v[&self.get_y(b.to_string())])/2.0f64));
                    },
                    Location::Unknown       =>
                    {
                        //Expression::from(namey).eq(namex),
                        //Expression::from(namey).eq(0f64),
                        if name!="X"
                        {
                            problem = problem.with(Exp::from(v[&namex]).eq(0.0));
                            problem = problem.with(Exp::from(v[&namey]).eq(0.0));
                        }
                    },
                    _ => {},
                }
            }
        }

         //problem.solve().unwrap();
        let solution = problem.solve().unwrap();
        //match problem.solve() 
        //{ 
          //  Ok(s)  => s, 
            //Err(e) => { println!("{e:?}"); return e }
        //};

        println!("{:?}",solution);
        
        Vec2::new(solution.value(v["Xx"]) as i64,
                  solution.value(v["Xy"]) as i64)
    }

/*
    fn fill(&mut self,start_id:usize)->usize
    {
        self.set_zero();

        let mut stack = vec![start_id];
        let mut new_stack:Vec<usize> = vec![];
        let mut dist = 1;

        while !stack.is_empty()
        {
            new_stack.clear();

            for id in stack.iter()
            {
                let node = self.graph.get_mut(&id).unwrap();
                let mut new_n = vec![];

                if node.get_count()==0
                {
                    node.set_count(dist);                
                    for n in node.neigh.iter()
                    {
                        new_n.push(*n);
                    }
                }

                for n in new_n
                {
                    //if let node = self.graph.get_key_value(&id).unwrap();
                    if self.graph.get(&n).unwrap().count==0
                    {
                        new_stack.push(n);
                    }
                }

                //println!("{:?}",new_stack.len());
                //println!("");
                
            }
            stack = new_stack.clone();
            dist+=1;
        }

        self.graph
            .values()
            .into_iter()
            .map(|n| n.count)
            .max()
            .unwrap()
    }
     */
}


pub fn part1(data:&[String])->String
{
    Solve::new(data).count1().to_string()
}

pub fn part2(data:&[String])->String
{  
    Solve::new(data).count2().to_string()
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
