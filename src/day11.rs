use super::tools;

//[a..b)
#[derive(Debug,Eq,Hash,PartialEq,Clone,Copy,PartialOrd,Ord)]
struct Range{
    a : i128,
    b : i128,
}

impl Range {
    const LO: i128 = i128::MIN/4;
    const HI: i128 = i128::MAX/4;

    fn new(a:i128)->Self
    {
        Self 
        {
            a, 
            b : a + 1,
        }
    }

    fn new2(a:i128,b:i128)->Self
    {
        Self 
        {
            a, 
            b
        }
    }

    fn left(i:i128)->Self
    {
        Self 
        {
            a : i128::MIN+2, 
            b : i
        }
    }

    fn right(i:i128)->Self
    {
        Self 
        {
            a : i,
            b : i128::MAX-2
        }
    }

    fn intersect(&self,o:Range)->bool
    {
        self.inside(o.a) || self.inside(o.b) || self.b == o.a || o.b==self.a ||
        o.inside(self.a) || o.inside(self.b) || self.a == o.b || o.a==self.b
    }

    fn sum(&self,o:Range)->Self
    {
        let a = self.a.min(o.a);
        let b = self.b.max(o.b);
        Self::new2(a, b)
    }

    fn inside(&self,x:i128)->bool
    {
        x>=self.a && x<self.b
    }

    fn valid(&self)->bool
    {
        self.b>self.a
    }

    fn clamp2(&self,a:i128,b:i128)->Self
    {
        Self::new2(self.a.max(a), 
                   self.b.min(b))
    }

    fn split2(&self,i:i128)->Vec<Self>
    {
        if !self.inside(i)
        {
            vec![Self::new2(self.a,self.b)]
        }
          else 
        {
            vec![Self::new2(self.a,     i),
                 Self::new2(     i,self.b)]
        }
    }

    fn len(&self)->i128
    {
        self.b - self.a 
    }

    fn offset(&self,i:i128)->Self
    {
        Self 
        {
            a : self.a + i,
            b : self.b + i,
        }
    }

    fn minus(&self)->Self
    {
        Self 
        {
            a : -self.b + 1,
            b : -self.a + 1,
        }
    }
}

#[derive(Clone,Copy,Debug)]
enum Equ
{
    Left(i128),
    Right(i128),
    LeftIf(i128,bool,i128),
    RightIf(i128,bool,i128),    
}

#[derive(Clone,Debug)]
struct Solve
{
    equations : Vec<Equ>,
    start     : i128,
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
                let v2 = v2s[1].parse::<i128>().unwrap();
                
                if r[1].contains("acc + ")
                {
                    let v = tools::split_to_string(&rl[0],"acc + ")[1].parse::<i128>().unwrap();
                    equations.push(Equ::RightIf(v,greater,v2));
                }
                else 
                {
                    let v = tools::split_to_string(&rl[0]," - acc")[0].parse::<i128>().unwrap();
                    equations.push(Equ::LeftIf(v,greater,v2));
                }                
            }
              else
            {
                if r[1].contains("acc + ")
                {
                    let v = tools::split_to_string(&r[1],"acc + ")[1].parse::<i128>().unwrap();
                    equations.push(Equ::Right(v));
                }
                else 
                {
                    let v = tools::split_to_string(&r[1]," - acc")[0].parse::<i128>().unwrap();
                    equations.push(Equ::Left(v));
                }
            }
        }
        
        Solve 
        {
            equations,            
            start:start as i128,
        }
    }

    fn count1(&mut self,n:i64,from:usize)->i64
    {
        let mut acc = n as i128;

        for e in &self.equations[from..]
        {

            match e
            {
                Equ::Left(v)            => {             acc  = *v - acc;   },
                Equ::Right(v)           => {             acc += *v;         },
                Equ::LeftIf( v, true,n) => { if acc>*n { acc  = *v - acc; } },
                Equ::LeftIf( v,false,n) => { if acc<*n { acc  = *v - acc; } },
                Equ::RightIf(v, true,n) => { if acc>*n { acc += *v;       } },
                Equ::RightIf(v,false,n) => { if acc<*n { acc += *v;       } },
            }
        }

        acc as i64
    }    

    fn merge(&self,mut v: Vec<Range>) -> Vec<Range> 
    {
        v.retain(|r| r.valid());
        v.sort();
        let mut out: Vec<Range> = vec![];

        for r in v 
        {
            match out.last_mut() 
            {
                Some(l) if r.a <= l.b => l.b = l.b.max(r.b),
                _                     => out.push(r),
            }
        }
        out
    }

    fn count2(&mut self)->i64
    {
        let mut set = vec![Range::new(self.start)];

        for e in self.equations.iter().rev() 
        {
            let mut next = vec![];

            for &r in &set 
            {
                match *e 
                {
                    Equ::Right(v)             =>    next.push(                  r.offset(-v)                ),
                    Equ::Left(v)              =>    next.push(                  r.minus().offset(v)         ),
                    // x > n ? v - x : x
                    Equ::LeftIf(v,  true, n)  => {  next.push(                  r.clamp2(Range::LO,n+1      ));
                                                    next.push(r.minus().offset(v).clamp2(n+1      ,Range::HI)); }
                    // x < n ? v - x : x
                    Equ::LeftIf(v, false, n)  => {  next.push(                  r.clamp2(n        ,Range::HI));
                                                    next.push(r.minus().offset(v).clamp2(Range::LO,n        )); }
                    // x > n ? x + v : x
                    Equ::RightIf(v, true , n) => {  next.push(                  r.clamp2(Range::LO,n+1      ));
                                                    next.push(       r.offset(-v).clamp2(n+1      ,Range::HI)); }
                    // x < n ? x + v : x.      
                    Equ::RightIf(v, false, n) => {  next.push(                  r.clamp2(n        ,Range::HI));
                                                    next.push(       r.offset(-v).clamp2(Range::LO,n        )); }
                }
            }

            set = self.merge(next);
        }

        set.iter().map(|r| r.len()).sum::<i128>() as i64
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
