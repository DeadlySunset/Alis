function forest(){
let boxes=[],seed=245,group="floor"
const rand=()=> (seed=seed*16807%2147483647)/2147483647,pick=a=>a[Math.floor(rand()*a.length)],{sin,cos,PI}=Math
function b(x,y,z,w,h,d,c){boxes.push([group,...[x,y,z,w,h,d].map(v=>+v.toFixed(4)),c])}
const gold='dc9c49',ivory='ffedd7',bark=['382838','503744','443044','372b42'],leaf=['22403f','306052','42684a','4c774c'],glow='ffbd66'
b(0,-.35,0,44,.5,46,'273638')
for(let x=-15;x<=15;x++)for(let z=-16;z<=14;z++){
let path=Math.abs(x-.55*sin(z*.8))<1.6
b(x,-.25+(path?0:rand()*.1-.06),z,1,.48,1,pick(path?['837280','98828a','857380','756877']:leaf))
if(path)for(let i=-1;i<=1;i++)b(x+i*.325,.002,z+rand()*.08,.31,.05,.87,pick(['ad9390','98828a','857380','786777']))
}
group='grove'
for(let side of [-1,1])for(let i=0;i<32;i++){
let x=side*(4+i%4*3+rand()*1.7),z=12-Math.floor(i/4)*4+rand()*2
if(i%4==0&&z>-6&&z<7)x+=side*2
let h=8+rand()*6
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
group='potion'
b(-2.8,1.34,2,.41,.49,.41,'66ffda');b(-2.8,1.61,2,.18,.16,.18,'96ffeb');b(-2.8,1.73,2,.22,.11,.22,gold);b(-2.8,1.34,2.22,.19,.16,.04,'eb678d')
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
