use std::collections::{HashMap, HashSet};
use super::vec2::Vec2;
use super::tools;

#[derive(Debug)]
struct Data 
{
    hash    : HashMap<Vec2,char>,   
    dx      : usize,
    dy      : usize,
}

impl Data {
    fn new(input: &[String]) -> Self 
    {
        let hash = tools::get_hash_table(input);
     
        Data 
        {
            hash,
            dx      : input[0].len(),
            dy      : input.len(),
        }
    }

    #[allow(unused)]
    fn print_vis(&self,vis:HashSet<Vec2>)
    {
        for y in 0..self.dy
        {
            for x in 0..self.dx
            {        
                let p = Vec2::new(x as i64,y as i64);                        
                let c = self.get(p.x as usize,p.y as usize);
                print!("{}", c);
            }
            println!();
        }
        println!();
    }

    fn count(&mut self)->usize
    {        
        let mut res = 0;
        for (x,y) in tools::get_2d_iter(0,self.dx,0,self.dy)
        {        
            for (x2,y2) in tools::get_2d_iter(0,self.dx,0,self.dy)
            {
                if self.is_rect(x, y, x2, y2)
                {
                    res+=1;
                }
            }           
        }            

        res
    }

    fn count2(&mut self)->usize
    {        
        tools::get_2d_iter(0,self.dx,0,self.dy)
        .iter()
        .map(|&(x,y)|
            tools::get_2d_iter(x,self.dx,0,self.dy)
            .iter()
            .map(|&(x2,y2)| if self.is_rect2(x as i64, y as i64, x2 as i64, y2 as i64) {1usize} else {0usize})
            .collect::<Vec<_>>()
            .iter()
            .sum::<usize>()
        ).sum::<usize>()/4
        /*
        let mut res = 0;
        for (x,y) in tools::get_2d_iter(0,self.dx,0,self.dy)
        {        
            for (x2,y2) in tools::get_2d_iter(0,self.dx,0,self.dy)
            {
                if self.is_rect2(x as i64, y as i64, x2 as i64, y2 as i64)
                {
                    res+=1;
                }
            }           
        }            

        res/4
         */
    }

    fn get(&self,x:usize,y:usize)->char
    {
        *self.hash.get(&Vec2::new(x as i64, y as i64)).unwrap_or(&'.')
    }

    fn get2(&self,x:i64,y:i64)->char
    {
        *self.hash.get(&Vec2::new(x as i64, y as i64)).unwrap_or(&'.')
    }

    fn is_rect(&self,x:usize,y:usize,x1:usize,y1:usize)->bool
    {
        let dx = (x1 as i64 - x as i64);
        let dy = (y1 as i64 - y as i64);
        dx==dy && dx>0 && dy>0 &&
        self.get(x,y)!='.' && 
        self.get(x1,y1)!='.' && 
        self.get(x1,y)!='.' && 
        self.get(x,y1)!='.'
    }

    fn is_rect2(&self,x:i64,y:i64,x1:i64,y1:i64)->bool
    {
        let dx = (x1 as i64 - x as i64);
        let dy = (y1 as i64 - y as i64);
        (dx!=0 || dy!=0) &&
        self.get2(x,y)!='.' && 
        self.get2(x+dx,y+dy)!='.' && 
        self.get2(x-dy,y+dx)!='.' && 
        self.get2(x+dx-dy,y+dy+dx)!='.'
    }

}


fn part1(data:&[String])->usize
{
    Data::new(data).count()
}

fn part2(data:&[String])->usize
{
    Data::new(data).count2()
}

#[allow(unused)]
pub fn solve(data:&[String])
{    
    println!("Day3");
    println!("part1: {}",part1(data));
    println!("part2: {}",part2(data));
}

#[allow(unused)]
fn get_test_data()->Vec<String>
{
   vec![
        "#####".to_string(),
        "#####".to_string(),
        "#####".to_string(),
        "#####".to_string(),
        "#####".to_string(),
    ]     
}

#[test]
fn test1_1()
{
    assert_eq!(part1(&get_test_data()),30);
}

#[test]
fn test1_2()
{
let vv = 
    vec![
        "#.#.#".to_string(),
        ".....".to_string(),
        "#.#.#".to_string(),
        ".....".to_string(),
        "#.#.#".to_string(),
    ];
    assert_eq!(part1(&vv),5);
}

#[test]
fn test1_3()
{
    let vv = 
    vec![
        "#..#".to_string(),
        ".##.".to_string(),
        ".##.".to_string(),
        "#..#".to_string(),
    ];
    assert_eq!(part1(&vv),2);
}

#[test]
fn test1_4()
{
    let vv = 
    vec![
        "#.###".to_string(),
        ".##.#".to_string(),
        "##.##".to_string(),
        ".#.#.".to_string(),
        ".##.#".to_string(),
    ];
    assert_eq!(part1(&vv),1);
}

#[allow(unused)]
fn get_test_data2()->Vec<String>
{
   vec![
        "#######".to_string(),
        "#######".to_string(),
        "#######".to_string(),
        "#######".to_string(),
        "#######".to_string(),
        "#######".to_string(),
        "#######".to_string(),
    ]     
}

#[test]
fn test2_1()
{
    assert_eq!(part2(&get_test_data2()),196);
}

#[test]
fn test2_2()
{
    let vv = 
    vec![
        "..#..".to_string(),
        ".....".to_string(),
        "#...#".to_string(),
        ".....".to_string(),
        "..#..".to_string(),
    ];
    assert_eq!(part2(&vv),1);
}

#[test]
fn test2_3()
{
    let vv = 
    vec![
        "..#....".to_string(),
        "....#..".to_string(),
        ".#....#".to_string(),
        "...#...".to_string(),
        "#....#.".to_string(),
        "..#....".to_string(),
        "....#..".to_string(),
    ];
    assert_eq!(part2(&vv),6);
}

#[test]
fn test2_4()
{
    let vv = 
    vec![
        "#.###".to_string(),
        ".##.#".to_string(),
        "##.##".to_string(),
        ".#.#.".to_string(),
        ".##.#".to_string(),
    ];
    assert_eq!(part2(&vv),5);
}


