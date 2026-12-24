function forest(){
let boxes=[],seed=245,group="floor"
const rand=()=> (seed=seed*16807%2147483647)/2147483647,pick=a=>a[Math.floor(rand()*a.length)],{sin,cos,PI}=Math
// Second stream for path detail, independent of the layout stream above.
let seed2=991
const rand2=()=> (seed2=seed2*16807%2147483647)/2147483647,pick2=a=>a[Math.floor(rand2()*a.length)]
function b(x,y,z,w,h,d,c){boxes.push([group,...[x,y,z,w,h,d].map(v=>+v.toFixed(4)),c])}
const gold='dc9c49',ivory='ffedd7',bark=['382838','503744','443044','372b42'],leaf=['22403f','306052','42684a','4c774c'],glow='ffbd66'
b(0,-.35,0,44,.5,46,'273638')
for(let x=-15;x<=15;x++)for(let z=-16;z<=14;z++){
let path=Math.abs(x-.55*sin(z*.8))<1.6
b(x,-.25+(path?0:rand()*.1-.06),z,1,.48,1,pick(path?['837280','98828a','857380','756877']:leaf))
if(path){
// Burn the six draws the old plank overlay used, so everything after the path stays put.
for(let k=0;k<6;k++)rand()
let edge=Math.abs(x-.55*sin(z*.8))>.75
b(x,-.003,z,.98,.02,.98,pick2(['2f4d3b','37563f','3f5d45']))
for(let sx of [-.25,.25])for(let sz of [-.25,.25]){
if(rand2()<(edge?.35:.05)){
let n=1+Math.floor(rand2()*3)
group='grove'
for(let k=0;k<n;k++){let h=.12+rand2()*.22;b(x+sx+rand2()*.3-.15,h/2,z+sz+rand2()*.3-.15,.05,h,.05,pick2(['4c774c','5a8a52','6a9a5a']))}
group='floor'
continue
}
let w=.33+.15*rand2(),d=.33+.15*rand2(),h=.07+.07*rand2()
b(x+sx+(rand2()-.5)*.08,h/2-.02+rand2()*.025,z+sz+(rand2()-.5)*.08,w,h,d,pick2(['8a7a88','7d6f80','938593','6f6577','9a8c97']))
if(rand2()<.3)b(x+sx+(rand2()-.5)*.2,h-.015+rand2()*.025,z+sz+(rand2()-.5)*.2,.14+.1*rand2(),.03,.12+.1*rand2(),pick2(['4c774c','5a8a52','42684a']))
}
}
}
// Trees. The original pass still runs silently (muted) so the layout stream, and with
// it every plant placed after the trees, stays exactly where it was; it only records
// where each tree stands. Shapes come from their own stream.
let muted=false,stands=[]
const real=b
b=(...a)=>{if(!muted)real(...a)}
muted=true
group='grove'
for(let side of [-1,1])for(let i=0;i<32;i++){
let x=side*(4+i%4*3+rand()*1.7),z=12-Math.floor(i/4)*4+rand()*2
if(i%4==0&&z>-6&&z<7)x+=side*2
let h=8+rand()*6
stands.push([side,x,z,h])
for(let j=0;j<13;j++){
let r=1.1+2/(j+1)
b(x+side*sin(j*.46)*.52,j*h/13,z,r,h/13+.1,r,pick(bark))
if(j>5&&j%2==0){
let a=x-side*(rand()*2+1)
b((a+x)/2,j*h/13,z,Math.abs(a-x)+.6,.6,.7,pick(bark))
for(let k=0;k<6;k++)b(a+rand()*3-1.5,j*h/13+rand(),z+rand()*3-1.5,2+rand(),.8+rand(),2,pick(leaf))
}
if(j<7){
b(x-side*j*.44,1.8-j*.32,z+.15*j,1,.84,1,pick(bark))
b(x-side*j*.44,2.25-j*.32,z+.15*j,1,.15,1,pick(leaf))
}
}
}
muted=false
let seed3=1471
const r3=()=> (seed3=seed3*16807%2147483647)/2147483647,pick3=a=>a[Math.floor(r3()*a.length)],span=(a,c)=>a+(c-a)*r3()
const barks=[['382838','2f2230','44303f'],['503744','45303c','5a4050'],['443044','3a2a3c','4f3a4c'],['372b42','2e2438','42344e']]
const leaves=[['22403f','306052','42684a','4c774c'],['3d5a3a','4d6b3f','5b7a45','35502f'],['3b3a5a','4a4670','2f3d55','55507a']]
group='trees'
for(let [side,x,z,h] of stands){
const kind=r3()<.6?'oak':r3()<.6?'tall':'leaning'
const bark=pick3(barks),leaf=kind=='tall'&&r3()<.5?leaves[2]:pick3(leaves)
const n=Math.round(span(12,16)),seg=h/n
const r0=kind=='tall'?span(.5,.75):span(.85,1.35),flare=span(1,2.2)*(kind=='tall'?.5:1)
const lean=kind=='leaning'?-side*span(.06,.11):span(-.03,.03),twist=span(.2,.6),ph=r3()*6.3,leanz=span(-.04,.04)
const at=j=>[x+lean*j*seg+twist*sin(j*.5+ph),z+leanz*j*seg+.5*twist*cos(j*.4+ph)]
for(let j=0;j<n;j++){
const [cx,cz]=at(j),r=r0*(1-.55*j/n)+flare*Math.exp(-j*.9)
b(cx,j*seg,cz,r,seg+.1,r,pick3(bark))
if(r3()<.35){const a=r3()*6.3;b(cx+cos(a)*r*.45,j*seg+span(-.2,.2),cz+sin(a)*r*.45,r*.45,seg*.7,r*.45,pick3(bark))}
}
// Roots arch out and down; never into the walkway (|x| < 4.45).
for(let k=0,m=Math.round(span(3,5));k<m;k++){
const a=k*6.3/m+span(-.4,.4),len=span(1.2,2.1)*(kind=='tall'?.7:1)
for(let s2=1;s2<=4;s2++){
const t=s2/4,rx=x+cos(a)*len*t,rz=z+sin(a)*len*t
if(Math.abs(rx)<4.45)break
const y=.9*(1-t)**1.5,th=.7*(1-t*.6)
b(rx,y,rz,th,th*.8,th,pick3(bark))
if(s2<4&&r3()<.5)b(rx,y+th*.45,rz,th*.9,.08,th*.9,pick3(leaf))
}
}
const clump=(cx,cy,cz,count,size)=>{
for(let k=0;k<count;k++){
const w=span(size*.6,size),d=span(size*.6,size)
b(cx+span(-1.2,1.2)*size*.6,cy+span(-.5,.6)*size*.5,cz+span(-1.2,1.2)*size*.6,w,span(.5,1.1)*size*.55,d,pick3(leaf))
}
if(kind!='oak'||r3()<.3)for(let k=0,v=Math.round(span(2,5));k<v;k++){
const len=span(.6,2.2)
b(cx+span(-1,1)*size*.5,cy-size*.3-len/2,cz+span(-1,1)*size*.5,.06,len,.06,pick3(leaf))
}
}
const branches=kind=='oak'?Math.round(span(3,5)):kind=='tall'?Math.round(span(1,3)):Math.round(span(2,3))
for(let k=0;k<branches;k++){
const j0=Math.floor(span(.45,.9)*n),[bx,bz]=at(j0)
const a=r3()<.6?(side>0?3.14:0)+span(-1.1,1.1):r3()*6.3
const len=kind=='tall'?span(1.4,2.4):span(2,4.5),rise=span(.25,.7)
let px=bx,py=j0*seg,pz=bz
for(let s2=1;s2<=6;s2++){
const t=s2/6,th=.55-.3*t
px=bx+cos(a)*len*t;pz=bz+sin(a)*len*t;py=j0*seg+len*rise*t+(kind=='leaning'?-.4*t*t*len:0)
b(px,py,pz,th,th,th,pick3(bark))
}
clump(px,py+.3,pz,Math.round(span(5,9)),span(1.5,2.6))
}
const [tx,tz]=at(n-1)
clump(tx,h,tz,Math.round(span(8,12)),kind=='tall'?span(1.6,2.2):span(2.2,3))
}
b=real
group='grove'
for(let i=0;i<680;i++){
let x=(i%2?1:-1)*(1.95+rand()*10),z=rand()*24-14,y=rand()*.42
b(x,y*.5,z,.125,y+.1,.13,pick(leaf))
if(i%4==0){
let c=pick(['ef85a4','eb678d','ffb1c6'])
b(x,y+.13,z,.34,.11,.14,c);b(x,y+.13,z,.14,.12,.34,c);b(x,y+.2,z,.1,.07,.1,gold)
}
if(i%9==0){
b(x,y+.26,z,.11,.55,.11,'bde6d9');b(x,y+.54,z,.55,.12,.55,'66ffda');b(x,y+.65,z,.36,.12,.36,'96ffeb')
}
}
group='frame'
for(let s of [-1,1]){
b(.99*s,1.65,-5,.24,3.3,.42,ivory)
b(.99*s,1.65,-4.78,.045,3.25,.04,gold)
for(let y of [.2,3.1])b(.99*s,y,-5,.36,.36,.54,ivory)
}
b(0,3.4,-5,2.44,.36,.6,ivory);b(0,3.56,-5,2.55,.09,.65,gold)
group='door'
b(0,1.62,-5,1.75,3.24,.15,'ebd2bc')
for(let y of [.72,2.28]){
b(0,y,-4.91,1.44,1.28,.05,gold);b(0,y,-4.87,1.35,1.19,.06,ivory)
}
b(.68,1.53,-4.76,.14,.32,.18,gold)
group='portal';b(0,1.62,-5.15,1.76,3.24,.06,'ffbd66')
group='watch'
for(let j=-15;j<=15;j++){
let w=Math.sqrt(15.7**2-j*j)*.22
b(3.55,1.25+j*.11,-1,w,.114,.48,gold)
if(Math.abs(j)<14)b(3.55,1.25+j*.11,-.74,w-.5,.114,.1,ivory)
}
for(let i=0;i<12;i++)b(3.55+sin(i*PI/6)*1.24,1.25+cos(i*PI/6)*1.24,-.64,.1,.15,.07,'332439')
for(let i=0;i<15;i++){
group='minute';b(3.55+i*.066,1.25+i*.05,-.56,.092,.092,.08,'31223a')
group='hour';b(3.55-i*.022,1.25-i*.048,-.55,.1,.1,.08,'31223a')
}
group='watch'
b(3.55,3.12,-1,.52,.33,.32,gold)
group='cup'
for(let i=0;i<30;i++)for(let j=0;j<6;j++){
let r=.5+j*.052
b(-2.8+r*cos(i*PI/15),.12+j*.18,2+r*sin(i*PI/15),.17,.18,.17,j==5?gold:ivory)
}
b(-2.8,.12,2,1,.2,1,ivory)
for(let i=0;i<20;i++)b(-3.55+.38*cos(i*PI/10),.57+.35*sin(i*PI/10),2,.13,.13,.12,gold)
// Infusion filling the cup: a teal surface with glinting cells, lighter at the rim.
group='tea'
for(let gx=-.6;gx<=.61;gx+=.08)for(let gz=-.6;gz<=.61;gz+=.08){
let d=Math.hypot(gx,gz)
if(d>.62)continue
let k=Math.round(gx/.08)*7+Math.round(gz/.08)*3
b(-2.8+gx,.93,2+gz,.08,.1,.08,d>.54?'5fae98':k%19==0?'96ffeb':k%2?'2f6f63':'3a7f70')
}
// The flask stands in the infusion, half sunk below the rim.
group='potion'
b(-2.8,1.04,2,.41,.49,.41,'b07cff');b(-2.8,1.31,2,.18,.16,.18,'d9b8ff');b(-2.8,1.43,2,.22,.11,.22,gold);b(-2.8,1.04,2.22,.19,.16,.04,'eb678d')
// Floating teapot left of the cup; its pivot (TEAPOT in location.rs) is the body centre.
group='teapot'
{
let X=-4,Y=2.05,Z=2
for(let j=0;j<7;j++){
let r=.46*Math.sqrt(1-((j-3)/3.7)**2),n=Math.max(12,Math.round(r*50))
for(let i=0;i<n;i++){
// Roses on two staggered bands read as a pattern, not as a face.
let a=i*2*PI/n,rose=(j==2&&i%4==0)||(j==4&&i%4==2),leafy=(j==2&&i%4==1)||(j==4&&i%4==3)
b(X+r*cos(a),Y-.4+j*.12,Z+r*sin(a),.155,.125,.155,rose?'eb678d':leafy?'4c774c':j==6?gold:ivory)
}
}
b(X,Y-.43,Z,.5,.06,.5,ivory)
for(let i=0;i<14;i++)b(X+.2*cos(i*PI/7),Y+.37,Z+.2*sin(i*PI/7),.1,.06,.1,gold)
b(X,Y+.38,Z,.3,.05,.3,ivory);b(X,Y+.46,Z,.09,.1,.09,gold)
for(let k=0;k<6;k++)b(X+.42+k*.09,Y-.12+k*.07,Z,.12-k*.008,.11-k*.008,.12-k*.008,k==5?gold:ivory)
for(let i=0;i<11;i++){let a=PI/2+i*PI/10;b(X-.48+.22*cos(a),Y+.02+.22*sin(a),Z,.08,.08,.08,gold)}
}
group='lamps'
for(let [x,z,y] of [[-2.6,3,3.45],[-3,-2,2.8],[2.5,-4,3.6],[3,5,3.3]]){
b(x,y+3.3,z,.05,6,.05,gold);b(x,y,z,.42,.59,.42,glow)
for(let s of [-1,1]){
b(x,y+s*.34,z,.58,.11,.58,gold)
for(let t of [-1,1])b(x+s*.22,y,z+t*.22,.05,.6,.05,'513942')
}
}
return boxes
}
