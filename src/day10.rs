use std::collections::{HashMap, HashSet, VecDeque};
use super::vec2::Vec2;
use super::tools;

#[derive(Debug)]
struct Data 
{
    hash : HashMap<Vec2,char>,   
    s    : Vec<Vec2>,
}

impl Data {
    fn new(input: &[String]) -> Self 
    {
        let mut hash = tools::get_hash_table(input);

        let s: Vec<Vec2> = hash.iter()                                
                               .filter(|&(_,c)| *c=='@')
                               .map(|(v,_)| *v)                                
                               .collect::<Vec<Vec2>>();

        for p in s.iter()
        {
            hash.insert(*p,'.');
        }
      
        Data 
        {
            hash,
            s,            
        }
    }

    fn get(&self,p:Vec2)->char
    {
        *self.hash.get(&p).unwrap_or(&'#')
    }
  
    fn bfs(&mut self,s:Vec2)->usize
    {
        let mut q = VecDeque::new();
        q.push_back((s,0));
        
        let mut visited = HashSet::new();

        while !q.is_empty()
        {
            let (p,cost) = q.pop_front().unwrap();
            
            if self.get(p)=='S' { return cost; }
            
            if !self.walk(p) || visited.get(&p).is_some() { continue; }

            visited.insert(p);

            for np in p.around4()
            {
                q.push_back((np,cost+1));                
            }
        }
     
        0
    }    

    fn walk(&self,v:Vec2)->bool
    {
        ".S".contains(self.get(v))
    }

    fn bfsn(&mut self,s:Vec<Vec2>)->usize
    {
        let mut q = VecDeque::new();

        let sc = s.clone();
        q.push_back((sc,0));

        let mut first = true;
        let mut visited = HashSet::new();

        while !q.is_empty()
        {
            let (p,cost) = q.pop_front().unwrap();

            if visited.contains(&p) { continue; }

            visited.insert(p.clone());
            
            if !first && p.iter().all(|v| self.get(*v)=='S') 
            {
                return cost;
            }

            first = false;       
        
            let mut next = Vec::with_capacity(p.len());
            for &v in &p { next.push(if self.walk(v.r()) { v.r() } else { v }); }
            q.push_back((next, cost + 1));
            
            let mut next = Vec::with_capacity(p.len());
            for &v in &p { next.push(if self.walk(v.d()) { v.d() } else { v }); }
            q.push_back((next, cost + 1));
            
            let mut next = Vec::with_capacity(p.len());
            for &v in &p { next.push(if self.walk(v.l()) { v.l() } else { v }); }
            q.push_back((next, cost + 1));
            
            let mut next = Vec::with_capacity(p.len());
            for &v in &p { next.push(if self.walk(v.u()) { v.u() } else { v }); }
            q.push_back((next, cost + 1));
        }     

        0
    }   

    fn count1(&mut self)->usize
    {
        self.s.clone()
              .into_iter()
              .map(|x| self.bfs(x))
              .sum()
    }

    fn count2(&mut self)->usize
    {
        self.bfsn(self.s.clone())
    }
}

pub fn part1(data:&[String])->usize
{           
    let subs = data.split(|s| s.is_empty()).collect::<Vec<&[String]>>();
        subs.iter()
            .map(|s| Data::new(s).count1())
            .product()
}

pub fn part2(data:&[String])->usize
{
    let subs = data.split(|s| s.is_empty()).collect::<Vec<&[String]>>();
        subs.iter()
            .map(|s| Data::new(s).count2())
            .product()
}

#[allow(unused)]
pub fn solve(data:&[String])
{    
    println!("Day10");
    println!("part1: {}",part1(data));
    println!("part2: {}",part2(data))
}

#[test]
fn test1()
{
    let v = vec![
        "###################".to_string(),
        "#@#...#@....#@....#".to_string(),
        "#.#.#.#.###.#.#####".to_string(),
        "#...#.#.#.#.#.#...#".to_string(),
        "#.#####.#.#.#.#.#.#".to_string(),
        "#....S#...#S#...#S#".to_string(),
        "###################".to_string(),
    ];
    assert_eq!(part1(&v),28);
}

#[test]
fn test2()
{
    let v = vec![
        "###################".to_string(),
        "#@#...#@....#@....#".to_string(),
        "#.#.#.#.###.#.#####".to_string(),
        "#...#.#.#.#.#.#...#".to_string(),
        "#.#####.#.#.#.#.#.#".to_string(),
        "#....S#...#S#...#S#".to_string(),
        "###################".to_string(),
        "".to_string(),
        "#########################".to_string(),
        "#@..#.#@....#@..#.#@....#".to_string(),
        "#.###.#.#####.#.#.#####.#".to_string(),
        "#.....#.#...#.#.#.#.#...#".to_string(),
        "#####.#.#.###.###.#.#.###".to_string(),
        "#....S#....S#....S#....S#".to_string(),
        "#########################".to_string(),
        "".to_string(),
        "#########################".to_string(),
        "#@..#...#@....#.#@......#".to_string(),
        "#.#.#.#.#.#####.#.#.#####".to_string(),
        "#.#...#.#.#.....#.#.....#".to_string(),
        "#.#######.#.###.#.#####.#".to_string(),
        "#...#...#.#...#.#.#...#.#".to_string(),
        "#.#.#.###.###.#.#.###.#.#".to_string(),
        "#.#....S#.....#S#...#..S#".to_string(),
        "#########################".to_string(),
    ];

    assert_eq!(part1(&v),48384);
}

#[test]
fn test2_1()
{
    let v = vec![
        "###################".to_string(),
        "#@#...#@....#@....#".to_string(),
        "#.#.#.#.###.#.#####".to_string(),
        "#...#.#.#.#.#.#...#".to_string(),
        "#.#####.#.#.#.#.#.#".to_string(),
        "#....S#...#S#...#S#".to_string(),
        "###################".to_string(),
    ];
    assert_eq!(part2(&v),21);
}

#[test]
fn test2_2()
{
    let v = vec![
        "#########################".to_string(),
        "#@..#.#@....#@..#.#@....#".to_string(),
        "#.###.#.#####.#.#.#####.#".to_string(),
        "#.....#.#...#.#.#.#.#...#".to_string(),
        "#####.#.#.###.###.#.#.###".to_string(),
        "#....S#....S#....S#....S#".to_string(),
        "#########################".to_string(),
    ];
    assert_eq!(part2(&v),16);
}

#[test]
fn test2_3()
{
    let v = vec![
        "#########################".to_string(),
        "#@..#...#@....#.#@......#".to_string(),
        "#.#.#.#.#.#####.#.#.#####".to_string(),
        "#.#...#.#.#.....#.#.....#".to_string(),
        "#.#######.#.###.#.#####.#".to_string(),
        "#...#...#.#...#.#.#...#.#".to_string(),
        "#.#.#.###.###.#.#.###.#.#".to_string(),
        "#.#....S#.....#S#...#..S#".to_string(),
        "#########################".to_string(),
    ];
    assert_eq!(part2(&v),34);
}
