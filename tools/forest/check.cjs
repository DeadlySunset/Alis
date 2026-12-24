const fs=require('fs'),msg={},innerWidth=900,innerHeight=600,requestAnimationFrame=()=>{},c={getContext:()=>new Proxy({},{get:()=>()=>1})}
eval(fs.readFileSync(__dirname+'/ALIS.html','utf8').split('<script>')[1].split('</script>')[0]+`
for(let [code,n] of [['KeyW',29],['KeyA',11],['KeyE',1],['KeyD',24],['KeyW',16],['KeyE',1],['KeyA',13],['KeyW',20],['KeyE',1],['KeyW',9]]){
onkeydown({code});while(n--)frame(last+50);onkeyup({code});console.log(state,x,z,msg.textContent)}
if(state!==4)throw Error()
`)
