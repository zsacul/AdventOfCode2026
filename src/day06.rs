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
    used  : bool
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
            pos   : Vec2::new(-1,-1),
            used  : false
        }
    }

    fn neighbours(&self)->Vec<usize>
    {        
        self.neigh
            .iter()
            .copied()
            .collect::<Vec<usize>>()        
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

    fn dec_count(&mut self)
    {
        self.count-=1;
    }

    fn remove(&mut self,id:usize)
    {
        self.neigh.remove(&id);
        self.count = self.neigh.len();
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

            node.set_count(c);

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

    fn delete(&mut self,i:usize)
    {
        for n in self.graph.values_mut()
        {
            if n.neigh.remove(&i) 
            {
                n.count-=1;
            }
        }
        self.graph.remove(&i);
    }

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

    fn get_nodes_order(&self,i:usize)->Vec<usize>
    {
         self.graph
             .iter()
             .filter(|(_,n)| n.neigh.len()==i)
             .map(|(id,_)|*id)
             .sorted()
             .collect::<Vec<usize>>()
    }

    fn set_pos(&mut self,id:usize,x:i64,y:i64)
    {
        self.graph
            .get_mut(&id)
            .unwrap().pos =Vec2::new(x,y);
    }

    fn node(&mut self,id:usize)->&mut Node
    {
        self.graph.get_mut(&id).unwrap()
    }

    fn used(&self,n:usize)->bool
    {
        self.graph.get(&n).unwrap().used
    }

    fn use_node(&mut self,nn:usize)
    {
        self.graph.get_mut(&nn).unwrap().used = true;

        for (id,n) in self.graph.iter_mut()
        {
            let ids = n.neigh.iter().copied().collect::<Vec<usize>>();
        
            if ids.contains(&nn)
            {
                n.neigh.remove(&nn);
                if n.count>0 {n.count-=1;}
            }        
        }
    }

    fn fill_edge(&mut self,edges:&Vec<usize>,act_id:usize,s:Vec2,e:Vec2)->usize
    {
        let dim = s.distance2v(&e);
        let mut act_id = act_id;

        let mut xx = s.x;
        let mut yy = s.y;
        let del = e.sub(s.x,s.y).signum();

        for _ in 0..dim
        {
           self.set_pos(act_id,xx,yy);

           println!("[{xx},{yy}] {act_id}");

           xx+=del.x;
           yy+=del.y;

           let n = self.node(act_id).neighbours();
           let next = n.iter().find(|i| n.contains(i) && edges.contains(i) && !self.used(**i));
           self.use_node(act_id);

           if let Some(id)=next
           {
               act_id = *id;
           }
               else 
           {
               return act_id;
           }                       
        }

        act_id
    }

    fn get_neight(&self,id:usize)->Vec<usize>
    {
        self.graph.get(&id).unwrap().neigh.iter().copied().collect::<Vec<usize>>()
    }

    fn eat_rect(&mut self,act_id:usize,d:i64,it:i64)
    {
        let mut corners = self.get_nodes_order(2);
        let mut edge    = self.get_nodes_order(3);
        let mut dist    = corners.iter()
                                 .enumerate()
                                 .map(|(id,n)| (self.compute_distance(act_id,*n),id))
                                 .collect::<Vec<(usize,usize)>>();
        dist.sort();
        
        let id_s = act_id;

        for i in corners.clone()
        {
            if i!=id_s
            {
                edge.push(i);
            }
        }

        //println!("corners=>{:?}",corners);
        //println!("edges  =>{:?}",edge);
        //println!("dists {:?}",dist);
        
        //let id_e = dist[2].1;
        //self.eat_rect(corners[dist[1].1],dist[2].1,dd,0);               

        let s  = Vec2::new( it   , it   );
        let e  = Vec2::new(-it+ d, it   );
        let o1 = self.fill_edge(&edge,act_id,s,e);

        let s  = Vec2::new(-it+ d, it   );
        let e  = Vec2::new(-it+ d,-it+ d);
        let o2 = self.fill_edge(&edge,o1    ,s,e);

        let s  = Vec2::new(-it+ d,-it+ d);
        let e  = Vec2::new( it   ,-it+ d);
        let o3 = self.fill_edge(&edge,o2    ,s,e);

        let s  = Vec2::new(it    ,-it+ d);
        let e  = Vec2::new(it    , it   );
        let o4 = self.fill_edge(&edge,o3    ,s,e);

        let ids = edge.clone();
        //println!("ids {:?}",ids);

        for id in ids
        {
            for nn in self.get_neight(id)
            {
                if edge.contains(&nn)
                {   
                    //println!("{id} {nn}");
                    self.graph.get_mut(&nn).unwrap().count-=1;
                    self.graph.get_mut(&nn).unwrap().neigh.remove(&id);
                }            
            }
        }

        if d>1
        {
            let ne = self.get_neight(o4);

            if ne.len()>0
            {
                let id_s = ne[0];
                //println!("next start {id_s}");
    
                if d-2>1
                {
                    self.eat_rect(id_s,d,it+1);
                }
            }
        }
    }

    fn get_node_pos(&self,id:usize)->Vec2
    {
        self.graph.get(&id).unwrap().pos
    }

    fn count2(&mut self,a1:&Vec2,a2:&Vec2,a3:&Vec2,x:usize)->String
    {
        let corners = self.get_nodes_order(2);

        let c01 = self.compute_distance(corners[0],corners[1]);
        let c02 = self.compute_distance(corners[0],corners[2]);
        let c03 = self.compute_distance(corners[0],corners[3]);
        
        //println!("corners:{:?}",corners);
        //println!("c01,c02,c03 {c01} {c02} {c03}");       

        let dim = c01.min(c02).min(c03) as i64;
        //println!("diam={dim}");
        let dd = dim;

//4--9--2
//|  |  |
//1--6--5
//|  |  |
//3--8--7

        self.eat_rect(corners[0],dd,0);

        let id1_pos = self.find_pos_by_id(1);
        let id2_pos = self.find_pos_by_id(2);
        let id3_pos = self.find_pos_by_id(3);
        let idx_pos = self.find_pos_by_id(x);

        for y in 0..41i64
        {
            for x in 0..41i64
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
                                       .unwrap_or(999);

                    //print!(" {:0>4}",id); 
                }
            }
            //println!("");
        }    

        let tt = self.get_node_pos(x);
        let w1 = Self::area(idx_pos,id2_pos,id3_pos);
        let w2 = Self::area(id1_pos,idx_pos,id3_pos);
        let w3 = Self::area(id1_pos,id2_pos,idx_pos);

        let v1 = a1.mul(w1);
        let v2 = a2.mul(w2);
        let v3 = a3.mul(w3);
        let res = (v1.addv(v2).addv(v3)).div(w1+w2+w3);

        res.as_string()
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

    let a1 = Vec2::new(11,20);
    let a2 = Vec2::new(10,22);
    let a3 = Vec2::new(12,20);

    let res = Solve::new(&v).count2(&a1,&a2,&a3,7);

    assert_eq!(res,"12,22".to_string());
}


//12--3--20--7--15
//|   |   |   |  |
//1--18--9--25--4
//|   |   |   |  |
//22--14--6--11--19
//|   |   |   |  |
//8--24--16--2--21
//|   |   |  |   |
//13--5--23--10--17

#[test]
fn test3()
{
let v = vec![
    "12-3,1".to_string(),
    "3-20,18".to_string(),
    "20-7,9".to_string(),
    "7-15,25".to_string(),
    "15-4".to_string(),
    "1-18,22".to_string(),
    "18-9,14".to_string(),
    "9-25,6".to_string(),
    "25-4,11".to_string(),
    "4-19".to_string(),
    "22-14,8".to_string(),
    "14-6,24".to_string(),
    "6-11,16".to_string(),
    "11-19,2".to_string(),
    "19-21".to_string(),
    "8-24,13".to_string(),
    "24-16,5".to_string(),
    "16-2,23".to_string(),
    "2-21,10".to_string(),
    "21-17".to_string(),
    "13-5".to_string(),
    "5-23".to_string(),
    "23-10".to_string(),
    "10-17".to_string(),
];

    let a1 = Vec2::new(11,20);
    let a2 = Vec2::new(10,22);
    let a3 = Vec2::new(12,20);

    let res = Solve::new(&v).count2(&a1,&a2,&a3,7);

    assert_eq!(res,"12,20".to_string());
}

