use super::tools;

#[derive(Debug,Clone)]
struct Tile
{
     tab : Vec<Vec<char>>,
}

impl Tile
{
    fn new(s:&[String])->Self
    {
        Self
        {
            tab : s.iter()
                   .map(|l| l.chars().collect::<Vec<char>>() )
                   .collect::<Vec<Vec<char>>>()
        }       
    }

    fn bits(&self)->usize
    {
        self.tab
            .iter()
            .flatten()
            .filter(|&&c| c == '#')
            .count()
    }
}

struct Problem
{
    x : usize,
    y : usize,
    presents : Vec<usize>,
}

impl Problem
{
    fn new(data:String)->Self
    {
        let s        = tools::split_to_string(&data, ": ");
        let dims     = tools::split_to_usize(&s[0],"x");
        let presents = tools::split_to_usize(&s[1]," ");

        Problem 
        {
            x : dims[0],
            y : dims[1],
            presents,
        }
    }

    fn bits(&self,tiles:&[Tile])->usize
    {        
        self.presents
            .iter()
            .enumerate()
            .map(|(i,&p)| tiles[i].bits()*p)
            .sum()
    }

    fn count(&self,bits:usize)->usize
    {
        let sum_presents = self.presents.iter().sum::<usize>();
        if 9*sum_presents<=(self.x/3)*(self.y/3) { return 1; }
        if bits>self.x*self.y { return 0;}
        1
    }
}

struct World
{
    problems : Vec<Problem>,
    all_bits : Vec<usize>,
}

impl World {
    fn new(data:&[String])->Self
    {
        let sections: Vec<&[String]> = data.split(|line| line.is_empty()).collect();         

        let tiles:Vec<Tile> = sections[0..sections.len()-1]
                              .iter()
                              .map(|s| Tile::new(&s[1..=3]))
                              .collect();

        let mut all_bits= vec![];
        let mut problems = vec![];

        for line in sections[sections.len()-1]
        {
            let problem = Problem::new(line.to_string());
            all_bits.push(problem.bits(&tiles));
            problems.push(problem);
        }

        World 
        {
            problems,
            all_bits,
        }
    }

    fn count(&self)->usize
    {
        self.problems
            .iter()
            .enumerate()
            .map(|(i, p)| p.count(self.all_bits[i]))
            .sum()
    }

}

fn part1(data:&[String])->usize
{    
    World::new(data).count()
}

#[allow(unused)]
pub fn solve(data:&[String])
{     
    println!("Day12");
    println!("part1: {}",part1(data));
}
