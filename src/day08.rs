use super::tools;

struct Data
{
    seed : String,
    data : Vec<(usize,usize)> 
}

impl Data
{
    fn new(seed:String)->Self
    {
        Self 
        {
            seed: seed.to_string(),
            data: vec![],
        }
    }

    fn get_to(&mut self,len:usize)
    {        
        let mut s = 0;
        let mut l = 1;
        let mut pass_len = self.seed.len();

        while pass_len<len
        {
            self.data.push((s,s+l));
            pass_len+=l;
            
            s+=1;
            l+=1;
            
        }
    }

    fn get_letter(&self,i:usize)->char
    {       
        if i<self.seed.len()
        {
            return self.seed.chars().nth(i).unwrap();
        }
              
        let see = self.seed.len();
        let mut pos = 0;
        
        let mut sum = pos;
        let mut id = 0usize;
        let mut size = 0;

        while pos+see<=i
        {
            size = self.data[id].1 - self.data[id].0; 
            pos+= size;
            id+=1;            
        }

        sum = pos-size;
        
        let pos = id + size-1 - (i-sum-see) -1;
        self.get_letter(pos)        
    }
}

fn count1(seed:String,s:usize,l:usize)->String
{
    let len = s+l-1;

    let mut pass = seed.to_string();
    let mut ss = 0;
    let mut ll = 1;

    while pass.len()<len
    {
        let rev = pass[ss..ss+ll].chars()  
                                 .rev()
                                 .collect::<String>();

        pass = format!("{}{}",pass,rev);
        ss+=1;
        ll+=1;
    }

    pass[s-1..s-1+l].to_string()
}

fn count2(seed:String,s:usize,l:usize)->String
{    
    let mut data = Data::new(seed);
    data.get_to(s+l+1);   
    
    (s..s+l).into_iter()
            .map(|l| data.get_letter(l-1))
            .collect::<String>()
}

fn parse_data(data:&[String])->(String,usize,usize)
{
    (
        tools::split_to_string(data[0].as_str(),"Seed: ")[1].to_string(),
        tools::split_to_string(data[1].as_str(),"Password start: ")[1].parse::<usize>().unwrap(),
        tools::split_to_string(data[2].as_str(),"Password length: ")[1].parse::<usize>().unwrap()
    )
}

fn part1(data:&[String])->String
{
    let (seed,s,e) = parse_data(data);
    count1(seed,s,e)
}

fn part2(data:&[String])->String
{
    let (seed,s,e) = parse_data(data);
    count2(seed,s+100_000_000_000_000,e)
}

#[allow(unused)]
pub fn solve(data:&[String])
{    
    println!("Day8");
    println!("part1: {}",part1(data));
    println!("part2: {}",part2(data));    
}


#[test]
fn test1()
{
    let v = vec![
        "Seed: abcde".to_string(),
        "Password start: 60".to_string(),
        "Password length: 8".to_string(),
    ];

    assert_eq!(part1(&v),"dceacbed".to_string());
}


#[test]
fn test2()
{    
    let v =    vec![
        "Seed: abcde".to_string(),
        "Password start: 60".to_string(),
        "Password length: 8".to_string(),
    ];

    assert_eq!(part2(&v),"edebcaac".to_string());
}
