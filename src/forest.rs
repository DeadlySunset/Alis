// Keep forest.tsv beside this module. Positions are centres, sizes are full extents.
#[derive(Debug,Clone)]
pub struct Block {
    pub group: &'static str,
    pub centre: [f32;3],
    pub size: [f32;3],
    pub srgb: [u8;3],
}
pub fn load() -> Result<Vec<Block>,usize> {
    include_str!("forest.tsv").lines().enumerate().map(|(i,row)| {
        let line = i+1;
        let mut f=row.split('\t');
        let group=f.next().ok_or(line)?;
        let mut n=[0f32;6];
        for v in &mut n {
            *v=f.next().ok_or(line)?.parse::<f32>().map_err(|_|line)?;
            if !v.is_finite(){return Err(line)}
        }
        let hex=f.next().ok_or(line)?;
        if hex.len()!=6 || f.next().is_some() || n[3..].iter().any(|v|*v<=0.) {return Err(line)}
        let [_,r,g,b]=u32::from_str_radix(hex,16).map_err(|_|line)?.to_be_bytes();
        Ok(Block{group,centre:[n[0],n[1],n[2]],size:[n[3],n[4],n[5]],srgb:[r,g,b]})
    }).collect()
}
#[test]
fn forest_is_complete(){
    let blocks=load().unwrap();
    assert_eq!(blocks.len(),6576);
    for id in ["portal","potion","door","watch","cup"]{
        assert!(blocks.iter().any(|item|item.group==id));
    }
}
