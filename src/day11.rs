use super::tools;

#[derive(Clone,Copy,Debug)]
enum Equ
{
    Left(i64),
    Right(i64),
    LeftIf(i64,bool,i64),
    RightIf(i64,bool,i64),    
}

#[derive(Clone,Debug)]
struct Solve
{
    equations : Vec<Equ>,
    start     : i64,
}

impl Solve 
{
    fn new(data:&[String],start:i64)->Self
    {
        let mut equations = vec![];
        for l in data
        {
            let r : Vec<String> = tools::split_to_string(l,"acc = ");
            
            if l.contains(" if ")
            {
                let rl: Vec<String> = tools::split_to_string(&r[1]," if ");


                let greater = rl[1].contains(" > ");
                let sep = if greater {" > "} else {" < "};
                let v2s = tools::split_to_string(&rl[1],sep);
                let v2 = v2s[1].parse::<i64>().unwrap();
                
                if r[1].contains("acc + ")
                {
                    let v = tools::split_to_string(&rl[0],"acc + ")[1].parse::<i64>().unwrap();
                    equations.push(Equ::RightIf(v,greater,v2));
                }
                else 
                {
                    let v = tools::split_to_string(&rl[0]," - acc")[0].parse::<i64>().unwrap();
                    equations.push(Equ::LeftIf(v,greater,v2));
                }                
            }
              else
            {
                if r[1].contains("acc + ")
                {
                    let v = tools::split_to_string(&r[1],"acc + ")[1].parse::<i64>().unwrap();
                    equations.push(Equ::Right(v));
                }
                else 
                {
                    let v = tools::split_to_string(&r[1]," - acc")[0].parse::<i64>().unwrap();
                    equations.push(Equ::Left(v));
                }
            }
        }
        
        Solve 
        {
            equations,            
            start
        }
    }

    fn count1(&mut self,n:i64,from:usize)->i64
    {
        let mut acc = n;

        for e in &self.equations[from..]
        {
            //println!("acc={acc}");

            match e
            {
                Equ::Left(v)            => {            acc = *v  - acc; },
                Equ::Right(v)           => {            acc = acc +  *v; },
                Equ::LeftIf( v, true,n) => { if acc>*n {acc = *v - acc;} },
                Equ::LeftIf( v,false,n) => { if acc<*n {acc = *v - acc;} },
                Equ::RightIf(v, true,n) => { if acc>*n {acc = acc + *v;} },
                Equ::RightIf(v,false,n) => { if acc<*n {acc = acc + *v;} },
            }
        }

        acc
    }    

    fn count2(&mut self)->i64
    {
        let mut acc = self.start;
        

        let mut req = self.equations.clone();
        req.reverse();

        let mut nums = vec![self.start];
        let mut nn = vec![];
        let mut id=0;


        for e in &req
        {
            let count = nums.len();
            println!("{id}: acc={}",count);

            for i in nums
            {
                acc = i;
                match e
                {
                    Equ::Left(v)            => { nn.push(*v  - acc); }//           acc = *v  - acc; },
                    Equ::Right(v)           => { nn.push(acc -  *v); }//           acc = acc +  *v; },
                    Equ::LeftIf( v, true,_) => { nn.push(*v  - acc); nn.push(acc);     } //if acc>*n {acc = *v - acc;} },
                    Equ::LeftIf( v,false,_) => { nn.push(*v  - acc); nn.push(acc);     } //if acc<*n {acc = *v - acc;} },
                    Equ::RightIf(v, true,_) => { nn.push(acc -  *v); nn.push(acc);     } //if acc>*n {acc = acc + *v;} },
                    Equ::RightIf(v,false,_) => { nn.push(acc -  *v); nn.push(acc);     } //if acc<*n {acc = acc + *v;} },
                }
            }            
            
            nn.sort();
            nn.dedup();
            //nums = nn.clone();

            if (count==nn.len())
            {
                nums = nn.clone();
            }
              else
            {
                nums = nn.iter()
                         .filter(|&&n| self.count1(n,self.equations.len()-1-id)==self.start)
                         .copied()
                         .collect::<Vec<i64>>();
            }

            id+=1;

        }


        println!("{:?}",nums);

        //nums.sort();
        //nums.dedup();        
        nums.len() as i64
    }    

   
   
}

fn part1(data:&[String],start:i64)->i64
{
    Solve::new(data,start).count1(start,0)
}

fn part2(data:&[String],start:i64)->i64
{
    Solve::new(data,start).count2()
}

#[allow(unused)]
pub fn solve(data:&[String])
{    
    println!("Day11");
    println!("part1: {}",part1(data,2026));
    println!("part2: {}",part2(data,2026));
}

#[test]
fn test1()
{
    let v = vec![
        "acc = acc + 48 if acc < 460".to_string(),
        "acc = 1538 - acc".to_string(),
        "acc = 2109 - acc if acc > 1055".to_string(),
        "acc = acc + 513".to_string(),
        "acc = acc + -8 if acc > 1554".to_string(),
        "acc = 3937 - acc".to_string(),
        "acc = 4773 - acc if acc > 2385".to_string(),
        "acc = acc + 1 if acc > 2380".to_string(),
        "acc = 4765 - acc if acc < 2382".to_string(),
        "acc = acc + -1 if acc < 2384".to_string(),
        "acc = 4769 - acc if acc < 2385".to_string(),
        "acc = acc + -359".to_string(),
    ];
    assert_eq!(part1(&v,2026),3545);
}

#[test]
fn test2()
{
    let v = vec![
        "acc = acc + 48 if acc < 460".to_string(),
        "acc = 1538 - acc".to_string(),
        "acc = 2109 - acc if acc > 1055".to_string(),
        "acc = acc + 513".to_string(),
        "acc = acc + -8 if acc > 1554".to_string(),
        "acc = 3937 - acc".to_string(),
        "acc = 4773 - acc if acc > 2385".to_string(),
        "acc = acc + 1 if acc > 2380".to_string(),
        "acc = 4765 - acc if acc < 2382".to_string(),
        "acc = acc + -1 if acc < 2384".to_string(),
        "acc = 4769 - acc if acc < 2385".to_string(),
        "acc = acc + -359".to_string(),
    ];
    assert_eq!(part2(&v,2026),40);
}