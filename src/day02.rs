fn part1(data:&str)->usize
{ 
    let pattern = "roygbv";
    let n = data.len();
    
    let mut cmd = 1;
    let mut res = 0;

    while res<n
    {
        while pattern.chars().nth(cmd%pattern.len()).unwrap()!=
                 data.chars().nth(res%n            ).unwrap()
        {
            cmd+=1;            
        }

        cmd += 1;
        res += 1;
    }

    cmd-1
}

fn dist(c:char,skip:usize)->usize
{
    "roygbv".repeat(9)
            .chars()
            .skip(skip)
            .position(|cc| cc==c)
            .unwrap()
}

fn part2(data:&str)->usize
{
    let mut pattern = data.to_string();
    let mut pos = 1;
    let mut pat = "".to_string();

    while pattern.len()>0
    {       
        let (best_dist,best_char) = 
        data.chars()
            .map(|s| (dist(s,pos),s))
            .max()
            .unwrap();

        pos+=best_dist;
        
        let n = pattern.clone()
                              .chars()
                              .filter(|c|*c==best_char)
                              .count();

        pat.push_str(best_char.to_string().repeat(n).as_str());
        pattern = pattern.replace(best_char, "");
    }

    part1(pat.as_str())
}

#[allow(unused)]
pub fn solve(data:&str)
{    
    println!("Day2");
    println!("part1: {}",part1(data));
    println!("part2: {}",part2(data));
}

#[test]
fn test1_1()
{
    let v = "obbvb";  
    assert_eq!(part1(&v),16);
}

#[test]
fn test1_2()
{
    let v = "roygbv";  
    assert_eq!(part1(&v),11);
}

#[test]
fn test1_3()
{
    let v = "vbgyor";  
    assert_eq!(part1(&v),30);
}

#[test]
fn test1_4()
{
    let v = "vvvvvv";  
    assert_eq!(part1(&v),35);
}

#[test]
fn test2_1()
{
    let v = "rybryb";
    assert_eq!(part2(&v),32);
}

#[test]
fn test2_2()
{
    let v = "vrvbvg";
    assert_eq!(part2(&v),33);
}

#[test]
fn test2_3()
{
    let v = "groovyyoyo";
    assert_eq!(part2(&v),55);
}

#[test]
fn test2_4()
{
    let v = "roygbvroygbvroygbv";
    assert_eq!(part2(&v),103);
}
