use std::collections::HashMap;

fn part1(data:&[String])->usize
{
    let mut h : HashMap<usize,usize> = HashMap::new();
    for ns in data
    {
        let n = ns.parse::<usize>().unwrap();
        let v = *h.get(&n).unwrap_or(&0);
        h.insert(n,v+1);
    }

    let mut vv:Vec<(&usize,&usize)> = h.iter().collect();
    vv.sort_by(|a,b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    let res = vv.iter()
                .take(3)
                .map(|a|a.0)
                .copied()
                .product();

    res
}

fn part2(data:&[String])->usize
{
    let mut h : HashMap<usize,usize> = HashMap::new();
    for ns in data
    {
        let n = ns.parse::<usize>().unwrap();
        if h.get(&n).is_none()
        {
           h.insert(n,1);
        }
          else
        {
            let v = h.get(&n).unwrap();
            h.insert(n,v+1);
        }
    }

    let mut vv:Vec<(&usize,&usize)> = h.iter().collect();
    vv.sort_by(|a,b| a.1.cmp(b.1).then(a.0.cmp(b.0)));
   let res = vv.iter()
               .take(3)
               .map(|a|a.0)
               .copied()
               .collect::<Vec<usize>>()
               .iter()
               .product();

    //println!("{:#?}",vv);
    res
}

#[allow(unused)]
pub fn solve(data:&[String])
{    
    println!("Day1");
    println!("part1: {}",part1(data));
    println!("part2: {}",part2(data));
}

#[test]
fn test1()
{
    let v = vec![
  ];
    assert_eq!(part1(&v),3);
}

#[test]
fn test2()
{
    let v = vec![
    ];
    assert_eq!(part2(&v),6);
}

