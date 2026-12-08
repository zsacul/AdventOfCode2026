use super::tools;

#[derive(Eq, PartialEq, Debug, Clone,Hash)]
struct Data
{
    seed : String,
    cache: String,
    data : Vec<(usize,usize)> 
}

impl Data
{
    #[allow(unused)]
    fn new(seed:String)->Self
    {
        Self 
        {
            seed:seed.to_string(),
            cache: count1(seed.to_string(),1,6),
            data: vec![],
        }
    }

    fn get_to(&mut self,l:usize)
    {        
        let mut pass = self.seed.to_string();
        let mut ss = 0;
        let mut ll = 1;
        let mut id = 1;
        let mut pass_len = pass.len();

        while pass_len<l
        {
            //let rev = pass[ss..ss+ll]
            self.data.push((ss,ss+ll));
            pass_len+=ll;
            
            //.chars().into_iter()
            //        .rev()
            //        .collect::<String>();
            //pass = format!("{}{}",pass,rev);
            ss+=1;
            ll+=1;
            id+=1;
            //println!("Step {id}:");
            //println!("{pass}");
            //println!("");
        }
    }

    fn get_letter(&self,i:usize,rev:bool)->char
    {
        
        if i<self.cache.len()
        {
            //return self.cache.chars().nth(i).unwrap();
        }

        if i<self.seed.len()
        {
            return self.seed.chars().nth(i).unwrap();
        }
        
        
        let see = self.seed.len();
        let mut pos = 0;
        
        let mut sum = pos;
        let mut id = 0usize;
        let mut size = 0;
        let mut ss = 0;

        while pos+see<=i
        {
            size = self.data[id].1 - self.data[id].0; 
            pos+= size;
            id+=1;
            ss+=size;
        }

        //let ll = self.data[id-1].1 - self.data[id-1].0;
        sum = pos-size;
        ss-=size;
        
       // println!("getletter={i} pos={pos} sum={sum} size={size} ss={ss}");
        
        //self.get_letter(ll-(i-sum),!rev)
        let mut po : i64 = id as i64  + size as i64 - 1i64 - (i as i64 - sum as i64 - see as i64 ) -1 as i64;//(ss as i64-1) -see as i64 -1i64;
        if po<0 {po=0;}
        //sum as i64;//i as i64-sum as i64;
        //po+= 1+(size as i64-1-(i as i64-ss as i64));
        // pos-1-sum+pos-i-1;
        //println!("{po}");

        //return 'x';
        self.get_letter(po as usize,!rev)
        //0 2 1 6 5 4 3
        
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
        let rev = pass[ss..ss+ll]                      
        .chars().into_iter()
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
    println!("seed[{seed}][{s}][{l}]");

    let mut data = Data::new(seed);
    data.get_to(s+l+10);

    let mut pass = "".to_string();

    for l in s..s+l
    {
        pass = format!("{pass}{}",data.get_letter(l-1,false));        
    }
    
    pass
}


fn part1(data:&[String])->String
{
    let seed = tools::split_to_string(data[0].as_str(),"Seed: ")[1].to_string();
    let s    = tools::split_to_string(data[1].as_str(),"Password start: ")[1].parse::<usize>().unwrap();
    let e    = tools::split_to_string(data[2].as_str(),"Password length: ")[1].parse::<usize>().unwrap();

    count1(seed,s,e)
}

//seed[]seed[0..1]seed[2..1]seed[6..3]
fn part2(data:&[String])->String
{
    let seed = tools::split_to_string(data[0].as_str(),"Seed: ")[1].to_string();
    let s    = tools::split_to_string(data[1].as_str(),"Password start: ")[1].parse::<usize>().unwrap() + 100_000_000_000_000;
    let e    = tools::split_to_string(data[2].as_str(),"Password length: ")[1].parse::<usize>().unwrap();

    count2(seed,s,e)
}

#[allow(unused)]
pub fn solve(data:&[String])
{    
    println!("Day8");
    println!("part1: {}",part1(data));
    println!("part2: {}",part2(data));    
}

#[allow(unused)]
fn get_test_data()->Vec<String>
{
    vec![
        "Seed: abcde".to_string(),
        "Password start: 60".to_string(),
        "Password length: 8".to_string(),
    ]
}

#[test]
fn test1()
{
    assert_eq!(part1(&get_test_data()),"dceacbed".to_string());
}

#[test]
fn test2_1()
{    
//    assert_eq!(part2(&get_test_data()),"dceacbed".to_string());
let v =    vec![
        "Seed: abcde".to_string(),
        "Password start: 1".to_string(),
        "Password length: 41".to_string(),
    ];


    assert_eq!(part2(&v),"abcdeacbedccaedebcaecdebcaaccdebcdeaccdeb".to_string());

//    assert_eq!(part2(&get_test_data()),"edebcaac".to_string());    
}

#[test]
fn test2_2()
{    
//    assert_eq!(part2(&get_test_data()),"dceacbed".to_string());
    let v =    vec![
        "Seed: abcde".to_string(),
        "Password start: 60".to_string(),
        "Password length: 8".to_string(),
    ];


    assert_eq!(part2(&v),"edebcaac".to_string());

//    assert_eq!(part2(&get_test_data()),"edebcaac".to_string());    
}
