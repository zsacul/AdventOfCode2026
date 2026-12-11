use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::VecDeque;
use itertools::Itertools;

use super::vec2::Vec2;

#[derive(Clone,Debug)]
struct Node
{
    neigh : HashSet<usize>,
    count : usize,    
    id    : usize,
    pos   : Vec2,
}

impl Node 
{
    fn new(neigh:&HashSet<usize>,id:usize)->Self
    {
        Node 
        {
            neigh : neigh.clone(),
            count : 0,
            id,
            pos : Vec2::new(-1,-1)
        }
    }

    fn add_connection(&mut self,n:usize)
    {
        self.neigh.insert(n);
    }

    fn set_count(&mut self,n:usize)
    {
        self.count = n;
    }

    fn get_count(&self)->usize
    {
        self.count
    }
}

struct Solve
{
     graph : HashMap<usize,Node>,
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
            let l   = line.split("-").collect::<Vec<&str>>();
            let ida = l[0].parse::<usize>().unwrap();
            let ids = l[1].split(',')
                          .map(|n| n.parse::<usize>().unwrap())
                          .collect::<Vec<usize>>();

            for id in ids
            {
                res.add_connection(ida,id);
                res.add_connection(id ,ida);
            }
        };

        res
    }

    fn add_connection(&mut self,a:usize,b:usize)
    {
        if !self.graph.contains_key(&a)
        {
            let mut node = Node::new(&HashSet::new(), a);
            node.add_connection(b);
            self.graph.insert(a, node);
        }
          else 
        {
           self.graph.get_mut(&a).unwrap().add_connection(b);
        }
    }

    fn set_zero(&mut self)
    {
        for n in self.graph.values_mut()
        {
            n.count=0;
        }
    }

    fn fill(&mut self,start_id:usize)->usize
    {
        self.set_zero();

        let mut stack = VecDeque::new();
        stack.push_back((start_id,0));
        let mut computed = HashSet::new();
        computed.insert(start_id);

        while !stack.is_empty()
        {
            let (id,c) = stack.pop_front().unwrap();
            let node = self.graph.get_mut(&id).unwrap();

            //if node.count==0
            {
                node.set_count(c);
            }

            for &n in &node.neigh
            {
                if computed.get(&n).is_none()
                {
                    computed.insert(n);
                    stack.push_back((n,c+1));
                }
            }
        }

        self.graph
            .values()
            .map(|n| n.count)
            .max()
            .unwrap()
    }

    fn count1(&mut self)->usize
    {
        let ids = self.graph
                      .values()
                      .map(|n| n.id)
                      .collect::<Vec<usize>>();

        let mut res = 0;
        let mut resm = usize::MAX;

        for n in ids
        {
            let v = self.fill(n);

            if v<resm
            {
                resm = v;
                res  = n;
            }
        }
        res
    }

    //"29,39",
    //"30,40",
    //"31,41",
    //"32,42",
    //"33,43",
    //"34,44",
    //"35,45",
    //"36,46",
    //"37,47",
    //"38,48",
    //"39,49",
    //"40,50",
    //"41,51",
    //"42,52",
    //"43,53",
    //"44,54",
    //"45,55",
    //"47,57",    
    //"46,56",
    
    //28,39+
    //29,59
    //39,28
    //27,38
    //28 39
    //39,40
    //39,52
    //67,-11
    //37,47
    //36,46

    fn dist(x0:i32,y0:i32,x1:i32,y1:i32)->i64
    {
        ((x1-x0).unsigned_abs() as usize + 
         (y1-y0).unsigned_abs() as usize) as i64
    }

    fn get_u(x:i32,y:i32)->i32
    {
        x+y
    }
    fn get_v(x:i32,y:i32)->i32
    {
        x-y
    }

    fn dist_cz(u0:i32,v0:i32,u1:i32,v1:i32)->usize
    {
        usize::max( (u1-u0).abs() as usize, (v1-v0).abs() as usize)        
    }

    fn compute_distance(&mut self,id:usize,id2:usize)->usize
    {
        self.fill(id);
        self.graph.get(&id2).unwrap().count
    }

    //"29,39",-
    //"30,40",-
    //"31,41",
    //"32,42",
    //"33,43",
    //"34,44",
    //"35,45",
    //"36,46",-
    //"37,47",-
    //"38,48",
    //"39,49",
    //"40,50",
    //"41,51",
    //"42,52",
    //"43,53",
    //"44,54",
    //"45,55",
    //"46,56",-
    //"47,57",-

    fn area(a:Vec2,b:Vec2,c:Vec2)->i64
    {
        (b.x-a.x)*(c.y-a.y) - (b.y-a.y)*(c.x-a.x)
    }

    fn find_pos_by_id(&self,id:usize)->Vec2
    {
        self.graph
            .iter()
            .find(|&(idn,n)| *idn==id)
            .unwrap().1.pos
    }


    fn count2(&mut self,a1:&Vec2,a2:&Vec2,a3:&Vec2,x:usize)->String
    {
        //let d1  = self.compute_distance(1,x) as i64;
        //let d2  = self.compute_distance(2,x) as i64;
        //let d3  = self.compute_distance(3,x) as i64;

        let corners = self.graph
                          .iter()
                          .filter(|(_,n)| n.neigh.len()==2)
                          .map(|(id,_)|*id)
                          .sorted()
                          .collect::<Vec<usize>>();

        let c01 = self.compute_distance(corners[0],corners[1]);
        let c02 = self.compute_distance(corners[0],corners[2]);
        let c03 = self.compute_distance(corners[0],corners[3]);
        
        println!("corners:{:?}",corners);
        println!("c01,c02,c03 {c01} {c02} {c03}");       

        let dim = c01.min(c02).min(c03) as i64;
        println!("diam={dim}");

        self.fill(corners[0]);
        for (_,n) in self.graph.iter_mut()
        {
            n.pos.y = n.count as i64;            
        }
  
        self.fill(corners[1]);
        for (_,n) in self.graph.iter_mut()
        {
            n.pos.x = n.count as i64;            
        }

        for (_,n) in self.graph.iter_mut()
        {
            let nx = n.pos.x+n.pos.y;
            let ny = dim - n.pos.x + n.pos.y;
            n.pos  = Vec2::new(ny,nx);
        }

        let id1_pos = self.find_pos_by_id(1);
        let offset_to_a = a1.subv(id1_pos);

        for (_,n) in self.graph.iter_mut()
        {
            n.pos.offset(&offset_to_a);
        }

        let id2_pos = self.find_pos_by_id(2);
        let id3_pos = self.find_pos_by_id(3);
        let idx_pos = self.find_pos_by_id(x);
        

        for y in 0..60i64
        {
            for x in 0..60i64
            {                       
                     if id1_pos.distance2(x, y)==0 { print!(" [1] "); }
                else if id2_pos.distance2(x, y)==0 { print!(" [2] "); }
                else if id3_pos.distance2(x, y)==0 { print!(" [3] "); }
                else if idx_pos.distance2(x, y)==0 { print!(" [X] "); }
                else if      a1.distance2(x, y)==0 { print!(" [A] "); }
                else if      a2.distance2(x, y)==0 { print!(" [B] "); }
                else if      a3.distance2(x, y)==0 { print!(" [C] "); }
                else 
                { 
                    let id = self.graph.iter()
                                       .find(|(_,n)| n.pos.x==x && n.pos.y==y)
                                       .map(|c| c.1.id)
                                       .unwrap_or(0);


                    print!(" {:0>4}",id); 
                }

//           if Self::dist_cz(a2u,a2v,u,v)==d1 &&
//              Self::dist_cz(a2u,a2v,u,v)==d2 &&
//              Self::dist_cz(a3u,a3v,u,v)==d3
/*
                let a1 = a1.distance2(x, y);
                let a2 = a2.distance2(x, y);
                let a3 = a3.distance2(x, y);
                let a4 = c0.distance2(x, y);
                let a5 = c1.distance2(x, y);
                let a6 = c2.distance2(x, y);
                let a7 = c3.distance2(x, y);

                     if a1==0 {print!("A")}
                else if a2==0 {print!("B")}
                else if a3==0 {print!("C")}
                else if a4==0 {print!("X")}
                else if a5==0 {print!("X")}
                else if a6==0 {print!("X")}
                else if a7==0 {print!("X")}
                else
                if (a1==d1 && a2==d2 && a3==d3)
                {
                   // res.push(format!("{x},{y}"));
                    print!("*");
                }
                  else 
                {
                    print!(".");
                }
                */
            }
            println!("");
        }

        let res = Vec2::new(0,0);
        //println!("{:#?}",res);
        res.as_string()
        //self.count22(self.svr_id,false,false)
    }

}

fn part1(data:&[String])->i64
{    
    Solve::new(data).count1() as i64
}

fn part2(data:&[String])->String
{
  let a1 = Vec2::new(47,30);
  let a2 = Vec2::new(29,59);
  let a3 = Vec2::new(56,35);

   Solve::new(data).count2(&a1,&a2,&a3,2026)

    //let a1 = Vec2::new(11,20);
    //let a2 = Vec2::new(10,22);
    //let a3 = Vec2::new(12,20);
//
    //Solve::new(data).count2(&a1,&a2,&a3,7)

}

#[allow(unused)]
pub fn solve(data:&[String])
{    
    println!("Day06");
    println!("part1: {}",part1(data));
    println!("part2: {}",part2(data));
}

#[test]
fn test1()
{
    let v = vec![
        "7-8".to_string(),
        "6-9,8".to_string(),
        "1-4,6".to_string(),
        "5-7,6,2".to_string(),
        "9-2,4".to_string(),
        "3-1".to_string(),
        "8-3".to_string(),
    ];
    assert_eq!(part1(&v),6);
}

#[test]
fn test2()
{
    let v = vec![
        "7-8".to_string(),
        "6-9,8".to_string(),
        "1-4,6".to_string(),
        "5-7,6,2".to_string(),
        "9-2,4".to_string(),
        "3-1".to_string(),
        "8-3".to_string(),
    ];
    assert_eq!(part2(&v),"12,22".to_string());
}
