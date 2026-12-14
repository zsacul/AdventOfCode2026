use std::collections::{HashMap, HashSet, VecDeque};
use super::vec2::Vec2;
use super::tools;

#[derive(Debug)]
struct Room
{
    hash : HashMap<Vec2,char>,
    mask : HashMap<Vec2,char>,
    id   : char,

}

impl Room {
    fn new(id:char,input: &[String],mask: &[String]) -> Self 
    {
        let hash = tools::get_hash_table(input);
        let mask = tools::get_hash_table(mask);
     
        Self 
        {
            hash,
            mask,         
            id,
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
            
            if !self.walk(p) || visited.contains(&p) { continue; }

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

    fn print(&self)
    {
        println!("{}",self.id);
        
        //println!("mask{:?}",self.mask);
    }
}

struct Data
{
    rooms : HashMap<char,Room>,
    mun   : usize,
    rec   : usize,
    dim   : usize,
}

impl Data 
{
    fn new(data:&[String])->Self
    {
        let subs = data.split(|s| s.is_empty()).collect::<Vec<&[String]>>();
        let mut rooms : HashMap<char,Room> = HashMap::new();

        let n=(subs.len()+1)/4;
        for i in 0..n
        {
            let id = subs[4*i][0].chars().nth(6).unwrap();
            //println!("room->{:?}",subs[4*i+1]);
            //println!("mask->{:?}",subs[4*i+2]);

            rooms.insert(id,Room::new(id, subs[4*i+1], subs[4*i+2]));
        }
        let dim = subs[0][0].len();

        Self
        {
            rooms,
            mun:1,
            rec:8,
            dim
        }

    }

    fn getr(&self,p:Vec2,level:usize)->char
    {
        '0' 
    }
    fn getm(&self,p:Vec2,level:usize)->char
    {
        '0'
    }

    fn get(&self,p:Vec2)->char
    {
        let d = self.dim as i64;
        let mut room = 'T';
        let mut p = p.clone();

        for i in 0..self.rec
        {
            let div = d.pow((self.rec-1-i) as u32) as i64;
           // println!("{} {} {:?} div={div} ",i,room,p);
            let lx = p.x/d;
            let ly = p.y/d;

            room = self.rooms
                       .get(&room)
                       .unwrap().get(Vec2::new(lx,ly));
            p.x -= (p.x/(div/d))*div;
            p.y -= (p.y/(div/d))*div;

           // println!("{:?}",p);
        }
//0123456789        
       // pr
       println!("");


//    125       
//
//125
        room
    }
  

    fn count1(&mut self)->usize
    {
        //for r in self.rooms.values()
        //{
            //r.print();
        //}
        let n = 25;

        for y in 0..n
        {
            for x in 0..n
            {
                print!("{}",self.get(Vec2::new(x, y)));
            }
            println!();
        }
        0
        //self.s.clone()
          //    .into_iter()
          //    .map(|x| self.bfs(x))
          //    .sum()
    }

    fn count2(&mut self)->usize
    {
        0
    }
}

pub fn part1(data:&[String])->usize
{           
    Data::new(data).count1()
}

pub fn part2(data:&[String])->usize
{
    0
    //let subs = data.split(|s| s.is_empty()).collect::<Vec<&[String]>>();
      //  subs.iter()
        //    .map(|s| Data::new(s).count2())
          //  .product()
}

#[allow(unused)]
pub fn solve(data:&[String])
{    
    println!("Day12");
    println!("part1: {}",part1(data));
    println!("part2: {}",part2(data))
}

#[allow(unused)]
fn get_test_data()->Vec<String>
{
   vec![
    "Room \"T\":".to_string(),
    "".to_string(),
    "92tt9".to_string(),
    "2929t".to_string(),
    "TTt2T".to_string(),
    "ttt29".to_string(),
    "99t9t".to_string(),
    "".to_string(),
    "##.##".to_string(),
    "##..#".to_string(),
    "..#..".to_string(),
    "#...#".to_string(),
    "##.##".to_string(),
    "".to_string(),
    "".to_string(),
    "Room \"t\":".to_string(),
    "".to_string(),
    "t9tt9".to_string(),
    "9t2tt".to_string(),
    "t9t9t".to_string(),
    "tt22t".to_string(),
    "9tt29".to_string(),
    "".to_string(),
    "##.##".to_string(),
    "##..#".to_string(),
    "..#..".to_string(),
    "#..##".to_string(),
    "##.##".to_string(),
    "".to_string(),
    "".to_string(),
    "Room \"9\":".to_string(),
    "".to_string(),
    "92229".to_string(),
    "ttt9t".to_string(),
    "t2ttt".to_string(),
    "t9t29".to_string(),
    "9tt9t".to_string(),
    "".to_string(),
    "##.##".to_string(),
    "###.#".to_string(),
    "..#..".to_string(),
    "#.###".to_string(),
    "##.##".to_string(),
    "".to_string(),
    "".to_string(),
    "Room \"2\":".to_string(),
    "".to_string(),
    "92299".to_string(),
    "222t2".to_string(),
    "222t2".to_string(),
    "9t222".to_string(),
    "29229".to_string(),
    "".to_string(),
    "##.##".to_string(),
    "#..##".to_string(),
    "..#..".to_string(),
    "##..#".to_string(),
    "##.##".to_string(),
    ]     
}

#[test]
fn test1()
{
    assert_eq!(part1(&get_test_data()),19472200);
}

#[test]
fn test2()
{
    let v = vec![

    ];

    assert_eq!(part1(&v),48384);
}

