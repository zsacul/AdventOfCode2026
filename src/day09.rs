
use std::collections::HashMap;
use super::vec2::Vec2;

struct Pipes 
{
    dx      : usize,
    dy      : usize,
    field   : Vec<Vec<char>>,
    visited : HashMap<Vec2,usize>,
}

enum Dirs
{
    u,
    l,
    r,
    d
}

impl Pipes 
{
    const U_DIR : &str = "┌┐|";
    const L_DIR : &str = "└┌-";
    const R_DIR : &str = "┘┐-";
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
            (true , true,    _,   _) => '┘',
            (true ,    _, true,   _) => '└',
            (true ,    _,    _,true) => '|',
            (   _ , true, true,   _) => '-',
            (   _ , true,   _, true) => '┐',
            (   _ ,    _, true,true) => '┌',
            _                        => panic!("???"),
        }
    }

    fn get_c2(t:bool,l:bool,r:bool,b:bool,et:bool,el:bool,er:bool,eb:bool)->char
    {
        //let mut r = '?';
        if t 
        {
        //    return
//                 if et {return '?';}
                 if el {return '┘';}
                 if er {return '└';}
                 if eb {return '|';}
          //  else {'?'};
        }

        //else 
        if l
        { 
        //    return
                 if et {return '┘';}
                // if el {return '?';}
                 if er {return '-';}
                 if eb {return '┐';}
          //  else {'?'};
        }
        //else 
        if r
        {   
            //return
                 if et {return '└';}
                 if el {return '-';}
               //  if er {return '?';}
                 if eb {return '┌';}
        //    else {'?'};
        }
        //else 
        if b
        {  
          //  return
                 if et {return '|';}
                 if el {return '┐';}
                 if er {return '┌';}
                // if eb {return '?';}
            //else {'?'};
        }
        //else
        //{
           // panic!("???");
            return '?';
        //}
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

    fn get(&self,v:Vec2)->char
    {
        self.field[v.y as usize][v.x as usize]
    }

    fn set(&mut self,v:Vec2,c:char)
    {
        self.field[v.y as usize][v.x as usize] = c;
    }

    fn gap_size(&mut self,p:&Vec2)->Vec<Vec2>
    {
        let mut res = 0;
        let mut stack = vec![p.clone()];
        let mut paint : Vec<Vec2> = vec![];

        while !stack.is_empty()
        {
            let v = stack.pop().unwrap();

            if self.get(v)=='.'
            {
                res += 1;
                //self.set(v,'?');
                paint.push(v);

                for n in v.around4()
                {
                    if self.get(n)=='.'
                    {
                        stack.push(n.clone());
                    }
                }
            }
        }
        for v in paint.iter()
        {
           // self.field[v.y as usize][v.x as usize]='.';
        }

        paint
    }

    fn up(&self,v:Vec2)->bool
    {
        Self::U_DIR.contains(self.get(v.u()))
    }
    
    fn left(&self,v:Vec2)->bool
    {
        Self::L_DIR.contains(self.get(v.l()))
    }
    
    fn right(&self,v:Vec2)->bool
    {
        Self::R_DIR.contains(self.get(v.r()))
    }

    fn down(&self,v:Vec2)->bool
    {
        Self::D_DIR.contains(self.get(v.d()))
    }

    
    fn teleport(&self,s:Vec2,dir:Dirs)->(Vec2,Dirs)
    {
        let mut c = self.get(s);
        let mut dir = dir;
        let mut v = s.clone();

        while c!='.'
        {     
            (v,dir)=
            match (c,dir)
            {
                ('-',Dirs::r) => (v.r(),Dirs::r),
                ('-',Dirs::l) => (v.l(),Dirs::l),
                ('|',Dirs::u) => (v.u(),Dirs::u),
                ('|',Dirs::d) => (v.d(),Dirs::d),
                ('┌',Dirs::u) => (v.r(),Dirs::r),
                ('┌',Dirs::l) => (v.d(),Dirs::d),
                ('┐',Dirs::r) => (v.d(),Dirs::d),
                ('┐',Dirs::u) => (v.l(),Dirs::l),
                ('└',Dirs::d) => (v.r(),Dirs::r),
                ('└',Dirs::l) => (v.u(),Dirs::u),
                ('┘',Dirs::r) => (v.u(),Dirs::u),
                ('┘',Dirs::d) => (v.l(),Dirs::l),
                (  _,      _) => panic!(),

            };
            c = self.get(v);

            if s.x==v.x && s.y==v.y
            {
                return (s,Dirs::d);
            }
           // println!("t{:?}",v);
        }
        //println!("{:?}",v);

        (v.clone(),dir)
    }

    fn find_way(&mut self,v:Vec2,left:i32)->bool
    {
        
        let mut cc = 0;

        if left<=0
        {
           // println!("checking");
           // self.print();

            if self.up(v)   { cc+=1; }
            if self.right(v){ cc+=1; }
            if self.down(v) { cc+=1; }
            if self.left(v) { cc+=1; }

            return cc==2;
        }

        if self.get(v)!='.'
        {   
            return false;
        }

        {            
            if self.up(v)   { cc+=1; }
            if self.right(v){ cc+=1; }
            if self.down(v) { cc+=1; }
            if self.left(v) { cc+=1; }
        }


        //println!("{:?} {left}. c={cc}",v);
        //self.print();

        if cc==2
        {
            if self.up(v) && self.left(v)
            {
                self.set(v,'┘'); 
                let (n,dir) = self.teleport(v.u(),Dirs::u);
                if self.find_way(n,left-1) { return true;}
            }
            if self.up(v) && self.right(v)
            {
                self.set(v,'└');
                let (n,dir) = self.teleport(v.u(),Dirs::u);
                if self.find_way(n,left-1) { return true;}
            }
            if self.up(v) && self.down(v)
            {            
                self.set(v,'|');
                let (n,dir) = self.teleport(v.u(),Dirs::u);
                if self.find_way(n,left-1) { return true;}
            }
            if self.left(v) && self.down(v)
            {            
                self.set(v,'┐');
                let (n,dir) = self.teleport(v.l(),Dirs::l);
                if self.find_way(n,left-1) { return true;}
            }
            if self.right(v) && self.down(v)
            {            
                self.set(v,'┌');
                let (n,dir) = self.teleport(v.d(),Dirs::d);
                if self.find_way(n,left-1) { return true;}
            }
            if self.left(v) && self.right(v)
            {
                self.set(v,'-');
                let (n,dir) = self.teleport(v.l(),Dirs::l);
                if self.find_way(n,left-1) { return true;}
            }
            self.set(v,'.');
            return false;
        }
         
        {
            if self.up(v)
            {
                self.set(v,'┘'); if self.find_way(v.l(),left-1) {return true};
                self.set(v,'└'); if self.find_way(v.r(),left-1) {return true};
                self.set(v,'|'); if self.find_way(v.d(),left-1) {return true};
                self.set(v,'.');
            }

            if self.left(v)
            {
                self.set(v,'┘'); if self.find_way(v.u(),left-1) {return true};
                self.set(v,'-'); if self.find_way(v.r(),left-1) {return true};
                self.set(v,'┐'); if self.find_way(v.d(),left-1) {return true};
                self.set(v,'.');
            }

            if self.right(v)
            {
                self.set(v,'└'); if self.find_way(v.u(),left-1) {return true};
                self.set(v,'-'); if self.find_way(v.l(),left-1) {return true};
                self.set(v,'┌'); if self.find_way(v.d(),left-1) {return true};
                self.set(v,'.');
            }

            if self.down(v)
            {
                self.set(v,'|'); if self.find_way(v.u(),left-1) {return true};
                self.set(v,'┐'); if self.find_way(v.l(),left-1) {return true};
                self.set(v,'┌'); if self.find_way(v.r(),left-1) {return true};
                self.set(v,'.');
            }
        }        

        self.set(v,'.');
        false
    }

    fn fill_gap(&mut self,v:&Vec2)
    {     
        let mut ss=0;   
        let mut start = Vec2::new(0,0);
        for y in 1..self.dy-1
        {
            for x in 1..self.dx-1
            {
                if self.get(Vec2::new(x as i64,y as i64))=='.'
                {
                    ss+=1;
                    start = Vec2::new(x as i64,y as i64);
                }
            }
        }

        //let cc = self.field.iter().filter(|c| c).count();

        let p = ss;//self.gap_size(v);
      //  println!("gap size:{:?} {}",v,ss);

        //for x in p.iter()
        {
            if self.find_way(start,ss as i32)
            {
                println!("found!");
                return;
            }
        }
    }

    fn fill_gaps(&mut self)
    {
        for y in 1..self.dy-1
        {
            for x in 1..self.dx-1
            {
                let p = Vec2::new(x as i64,y as i64);
                if self.get(p)=='.'
                {
                    self.fill_gap(&p);
                    //self.print();
     


                }
            }
        }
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
    let mut f = Pipes::new(data);
    f.print();

    while f.conv_all() {};
    f.print();

    f.fill_gaps();
    f.cost_all()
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

#[test]
fn test2_1()
{
    let v = vec![
        "F-7#F7".to_string(),
        "L.....".to_string(),
        "F..JF.".to_string(),
        "L..7..".to_string(),
        "F.....".to_string(),
        "L-J#LJ".to_string(),
    ];
    assert_eq!(part2(&v),662985);
}

#[test]
fn test2_2()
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
    assert_eq!(part2(&v),2663193);
}