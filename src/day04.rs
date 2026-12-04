use itertools::Itertools;

#[derive(Debug)]
struct Data 
{
    data : String,   
}

impl Data {
    fn new(data: String) -> Self 
    {    
        Data 
        {
            data,
        }
    }

    fn count1(&self)->usize
    {
        (1..=self.data.len()).find(|&i| self.ok(i))
                             .unwrap()
    }

    fn ok(&self,i:usize)->bool
    {
        for x in 0..i
        {
            let mut c = '?';
            for y in 0..(self.data.len()/i)+1
            {
                let cc = self.data.chars().nth(y*i+x).unwrap_or('?');

                if cc!='?'
                {
                    if c=='?' { c = cc; } 
                         else { if c!=cc { return false; } }
                }
            }
        }
        true
    }
}

fn part1(data:&[String])->usize
{    
    data.iter()
        .map(|line| Data::new(line.to_string()).count1())
        .sum()    
}

fn part2(data:&[String])->usize
{
    Data::new(data.iter().join("")).count1()
}

#[allow(unused)]
pub fn solve(data:&[String])
{    
    println!("Day4");
    println!("part1: {}",part1(data));
    println!("part2: {}",part2(data));
}

#[test]
fn test1_1()
{   
    assert_eq!(part1(&vec!["o??v???y".to_string()]),5);
}

#[test]
fn test1_2()
{   
    assert_eq!(part1(&vec!["??bg?v??".to_string()]),4);
}
#[test]
fn test1_3()
{   
    assert_eq!(part1(&vec!["??b?????".to_string()]),1);
}
#[test]
fn test1_4()
{   
    assert_eq!(part1(&vec!["???".to_string()]),1);
}

#[test]
fn test1_5()
{   
    assert_eq!(part1(&vec!["rgbrgbrgbr".to_string()]),3);
}

#[test]
fn test1_6()
{   
    assert_eq!(part1(&vec!["?rv".to_string()]),2);
}

#[test]
fn test1_7()
{   
    assert_eq!(part1(&vec!["o?".to_string()]),1);
}

#[test]
fn test1_8()
{   
    assert_eq!(part1(&vec!["???vg??".to_string()]),2);
}

#[test]
fn test1_9()
{   
    assert_eq!(part1(&vec!["?b???y".to_string()]),3);
}

#[test]
fn test1_10()
{   
    assert_eq!(part1(&vec!["???byro".to_string()]),4);
}
