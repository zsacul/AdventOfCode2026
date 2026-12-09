
use std::collections::{HashMap,VecDeque};
use good_lp::solvers::highs::HighsOptionValue::Bool;

use super::vec2::Vec2;

struct Pipes 
{
    dx      : usize,
    dy      : usize,
    field   : Vec<Vec<char>>,
    visited : HashMap<Vec2,usize>,
}

impl Pipes 
{
    const R_DIR : &str = "┘┐-";
    const U_DIR : &str = "┌┐|";
    const L_DIR : &str = "└┌-";
    const D_DIR : &str = "└┘|";

    fn new(data:&[String])->Self
    {
        let dx = data[0].len()+2;
        let dy = data.len()   +2;

        let mut res = Self 
        {
            dx,
            dy,
            field   : vec![vec!['#';dx];dy],
            visited : HashMap::new(),
        };

        for (y_pos,y) in data.iter().enumerate()
        {
            for x in 0..dx-2
            {
                res.field[y_pos+1][x+1] = Pipes::convert(y.chars().nth(x).unwrap_or('?'));
            }                
        }
        res
    }

    fn convert(c:char)->char
    {
        match c
        {
            'L' => '└',
            'J' => '┘',
            '7' => '┐',
            'F' => '┌',
             c  =>  c ,
        }
    }    

    fn get_c(t:bool,l:bool,r:bool,b:bool)->char
    {
        let k = (t,l,r,b);
        match k
        {
            (true , true,    _,   _)=>'┘',
            (true ,    _, true,   _)=>'└',
            (true ,    _,    _,true)=>'|',
            (   _ , true, true,   _)=>'-',
            (   _ , true,   _, true)=>'┐',
            (   _ ,    _, true,true)=>'┌',
            _                       =>panic!("???"),
        }
    }

    fn get_c2(t:bool,l:bool,r:bool,b:bool,et:bool,el:bool,er:bool,eb:bool)->char
    {
        if t {
            return
                 if et {' '}
            else if el {'┘'}
            else if er {'└'}
            else if eb {'|'}
            else {'?'};
        }

        else if l
        { 
            return
                 if et {'┘'}
            else if el {' '}
            else if er {'-'}
            else if eb {'┐'}
            else {'?'};
        }
        else if r
        {   
            return
                 if et {'└'}
            else if el {'-'}
            else if er {' '}
            else if eb {'┌'}
            else {'?'};
        }
        else if b
        {  
            return
                 if et {'|'}
            else if el {'┐'}
            else if er {'┌'}
            else if eb {' '}
            else {'?'};
        }
        else
        {
            panic!("???");
            return '?';
        }
    }

    fn convert4(c:char,t:char,l:char,r:char,b:char)->char
    {
        let mut e = 0;
        let et = t=='.';
        let el = l=='.';
        let er = r=='.';
        let eb = b=='.';

        if et { e+=1; }
        if el { e+=1; }
        if er { e+=1; }
        if eb { e+=1; }
        if e>=3 || c=='#' {return c;};

        let bt = Self::U_DIR.contains(t);
        let bl = Self::L_DIR.contains(l);
        let br = Self::R_DIR.contains(r);
        let bb = Self::D_DIR.contains(b);

        let mut cc = 0;
        if bt { cc+=1; }
        if bl { cc+=1; }
        if br { cc+=1; }
        if bb { cc+=1; }

        if cc==2
        {
            return Self::get_c(bt, bl, br, bb);
        }
        
        if cc==1 && e==1
        {
            return Self::get_c2(bt, bl, br, bb,et,el,er,eb);
        }

        if cc==0 && e==2
        {
            return Self::get_c(et, el, er, eb);
            //return  Self::get_c(et, el, er, eb);
        }

        let wt = t=='#' || (!bt && t!='.');
        let wl = l=='#' || (!bl && l!='.');
        let wr = r=='#' || (!br && r!='.');
        let wb = b=='#' || (!bb && b!='.');

        let m = (wt,wl,wr,wb);
        match m
        {            
            (true ,true ,false,false)=>'┌',
            (true ,false,true ,false)=>'┐',
            (false,false,true ,true )=>'┘',
            (false,true ,false,true )=>'└',
            //( _ ,'-','-', _ )=>'-',
            //m if  Self::R_DIR.contains(r) &&  Self::L_DIR.contains(l) =>'-',
            //m if  Self::U_DIR.contains(t) &&  Self::D_DIR.contains(b) =>'|',            
            //m if !Self::L_DIR.contains(l) && !Self::L_DIR.contains(b) =>'┌',

            //m if Self::U_DIR.contains(t) && l=='#'                  =>'|',            
            //m if Self::U_DIR.contains(t) && r=='#'                  =>'|',            
            //m if Self::D_DIR.contains(b) && l=='#'                  =>'|',            
            //m if Self::D_DIR.contains(b) && r=='#'                  =>'|',            
             _               => c ,
        }
    }

    fn conv_all(&mut self)->bool
    {
        let mut res = false;

        for y in 1..self.dy-1
        {
            for x in 1..self.dx-1
            {        
                let t = self.field[y-1][x  ];
                let l = self.field[y  ][x-1];
                let r = self.field[y  ][x+1];
                let b = self.field[y+1][x  ];
                let n = Self::convert4(self.field[y][x], t, l, r, b);

                if n!=self.field[y][x]
                {
                    self.field[y][x] = n;
                    res = true;
                }

            }
        }
        res
    }



    fn cost(c:char)->usize
    {
        match c
        {
            '|' => 2 ,
            '-' => 3 ,
            '┌' => 5 ,
            '┐' => 7 ,
            '└' => 11,
            '┘' => 13, 
            '#' => 0, 
            '.' => 0,
             c  => panic!("unknown [{c}]")
        }
    }

    fn cost_all(&mut self)->usize
    {
        let mut res = 0;

        for y in 1..self.dy-1
        {
            for x in 1..self.dx-1
            {                                
                let id = 1 + 1000*(x-1)+y-1;
                let cc = Self::cost(self.field[y][x]);

                res+=cc*id;
                //print!("{},{}[{}]={id}",x-1,y-1,self.field[y][x]);
                //println!(" {}*{}=={} all={res}",cc,id,cc*id);
            }
        }
        res
    }

    fn pos_ok_v(&self,p:Vec2)->bool
    {
        p.x>=0 && p.y>=0 && p.x<self.dx as i64 && p.y<self.dy as i64     
    }

    fn find_pos(&self,s:char)->Vec2
    {
        for y in 0..self.dy
        {
            for x in 0..self.dx
            {
                if self.field[y][x]==s
                {
                    return Vec2::new(x as i64,y as i64);
                }
            }
        }
        panic!("not found");
    }

    #[allow(unused)]
    fn print(&self)
    {
        for y in 0..self.dy
        {
            for x in 0..self.dx
            {
                let c = Self::convert(self.field[y][x]);
                print!("{}",c )
            }
            println!();
        }
    }

    #[allow(unused)]
    fn print_visited(&self)
    {
        for y in 0..self.dy
        {
            for x in 0..self.dx
            {
                let v = self.visited.get(&Vec2::new(x as i64,y as i64));
                if v.is_some()
                {
                    print!("{}",(('0' as i32) + ((*v.unwrap() as i32) %10)) as u8 as char);
                }
                  else
                {
                    print!(".");
                }
            }
            println!();
        }

    }






}

pub fn part1(data:&[String])->usize
{
    let mut f = Pipes::new(data);
    f.print();

    while f.conv_all() {};
    f.print();

    //let pos_s = f.find_pos('S');
    //f.replace_s(pos_s);
//    f.flood(pos_s,0);
    //*f.visited
      //.values()
      //.max()
      //.unwrap() 

    f.cost_all()
}

pub fn part2(data:&[String])->usize
{



    //let mut nf = Pipes::grow(&f);
    //nf.flood_o(Vec2::new(0,0));    
    //nf.count('.')
    0
}

#[allow(unused)]
pub fn solve(data:&[String])
{    
    println!("Day09");
    println!("part1:{}",part1(data));
    println!("part2:{}",part2(data));
}

#[test]
fn test1()
{
    let v = vec![
        "F-7".to_string(),
        "|#|".to_string(),
        "L-J".to_string(),
    ];

    assert_eq!(part1(&v),50104);
}

#[test]
fn test2()
{
    let v = vec![
        "..........".to_string(),
        ".|.F..|...".to_string(),
        "..|....-..".to_string(),
        "...L.F-..J".to_string(),
        "L...#...-.".to_string(),
        ".....-...|".to_string(),
        "..7#L..|..".to_string(),
        "|.........".to_string(),
        "..||..-.-.".to_string(),
        "..........".to_string(),
    ];
    
    assert_eq!(part1(&v),1853455);
}

#[test]
fn test3()
{
    let v = vec![
        "F7F-.....7".to_string(),
        "|||F..|L..".to_string(),
        "..||FJL-..".to_string(),
        "...LJF-..J".to_string(),
        "L..7#L..-7".to_string(),
        "F..JF-.F7|".to_string(),
        "|F7#L..|||".to_string(),
        "|||F...JLJ".to_string(),
        "||||..---7".to_string(),
        "LJLJL----J".to_string(),
    ];

    assert_eq!(part1(&v),1853455);
}

#[test]
fn test4()
{
    let v = vec![
        "...#..".to_string(),
        "......".to_string(),
        "F...F.".to_string(),
        "L..7..".to_string(),
        "......".to_string(),
        "...#..".to_string(),
    ];
        assert_eq!(part1(&v),290521);
}
