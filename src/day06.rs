use std::collections::HashMap;
use std::collections::HashSet;

#[derive(Clone,Debug)]
struct Node
{
    neigh : HashSet<usize>,
    count : usize,    
    id    : usize,
}

impl Node {
    fn new(neigh:&HashSet<usize>,id:usize)->Self
    {
        Node 
        {
            neigh : neigh.clone(),
            count : 0,
            id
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

            //graph.insert(find_id(l[0], &mut mapping), Node::new(&ids));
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
        if self.graph.get(&a).is_none()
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

    fn count1(&mut self)->usize
    {
        let ids = self.graph
                      .values()
                      .map(|n| n.id)
                      .collect::<Vec<usize>>();

        let mut res = 0;
        let mut resm = usize::MAX;

        //ids.iter()
        //   .map(|n| (self.fill(*n),*n))
        //   .min()
        //   .unwrap();

        println!("hello");
        println!("{:?}",self.graph);

        for n in ids
        {
            let v = self.fill(n);
            println!("{v}=>{n}");

            if v<resm
            {
                resm = v;
                res = n;
            }
        }

        println!("res={:?}",res);

        //res.1
        res
        //{
          //  let res = ;
            //println!("{n}->{res}");
            //n.id
        //}
        //println!("{:?}",self.graph);
        //0
        //self.count(self.you_id,self.out_id)
    }

    fn dist(x0:i32,y0:i32,x1:i32,y1:i32)->usize
    {
        (x1-x0).abs() as usize + 
        (y1-y0).abs() as usize
    }
    
    //28,39
    //39,28
    //27,38
    //28 39
    //39,40
    //39,52

    fn count2(&mut self)->usize
    {
        let r1 = self.fill(1);
        let d1 = self.graph.get(&2026).unwrap().count;
        let r2 = self.fill(2);
        let d2 = self.graph.get(&2026).unwrap().count;
        let r3 = self.fill(3);
        let d3 = self.graph.get(&2026).unwrap().count;

        println!("d1-d3 {d1} {d2} {d3}");

        for y in 0..10000
        {
            for x in 0..10000
            {
                if Self::dist(47,30,x,y)==d1 && 
                   Self::dist(29,59,x,y)==d2 &&
                   Self::dist(56,35,x,y)==d3 
                {
                    println!("{x},{y}");
                }
            }
        }
        0
        //self.count22(self.svr_id,false,false)
    }

}

fn part1(data:&[String])->i64
{
    Solve::new(data).count1() as i64
}

fn part2(data:&[String])->i64
{
    Solve::new(data).count2() as i64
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
    ];
    assert_eq!(part2(&v),2);
}

