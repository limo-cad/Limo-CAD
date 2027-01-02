/* Browser-side painter and encoder for the approved box-width storyboard. */
(() => {
  "use strict";
  const DURATION = 7.2;
  const INK = "#202A33";
  const PAPER = "#F4E3C8";
  const ORANGE = "#D96A38";
  const GRID = "#364956";
  const PANEL = "#283744";
  const LIGHT = "#E8EEF0";

  const TILE = 256;
  const gameFrames = [
    ["observe-0", 0, 0],
    ["observe-1", 1, 0],
    ["inspect-0", -4, 0],
    ["inspect-1", -2, 0],
    ["step-0", -3, 0],
    ["step-1", 5, 6],
    ["step-2", -2, 1],
    ["settle", 0, 0],
  ];

  function canvas(width, height) {
    const element = document.createElement("canvas");
    element.width = width;
    element.height = height;
    return element;
  }

  function character(ctx, sprite, x, baseline, width, angle = 0, lift = 0) {
    const height = width * sprite.naturalHeight / sprite.naturalWidth;
    ctx.save();
    ctx.translate(x, baseline - lift);
    ctx.rotate(angle * Math.PI / 180);
    // These are original artwork transforms used as animation frames.
    ctx.drawImage(sprite, -width / 2, -height, width, height);
    ctx.restore();
  }

  function atlas(sprite) {
    const sheet = canvas(TILE * 4, TILE * 2);
    const ctx = sheet.getContext("2d");
    const frames = {};
    gameFrames.forEach(([name, angle, lift], i) => {
      const x = (i % 4) * TILE;
      const y = Math.floor(i / 4) * TILE;
      character(ctx, sprite, x + 128, y + 232, 210, angle, lift);
      frames[name] = {x, y, w:TILE, h:TILE};
    });
    return {
      image: sheet.toDataURL("image/png"),
      metadata: {
        image:"annie-atlas.png",
        frameSize:[TILE,TILE],
        pivot:[128,232],
        origin:"approved transparent Annie sprite; rigid transforms",
        frames,
        clips:{
          observe:{loop:true,frames:[["observe-0",570],["observe-1",340],["observe-0",350]]},
          inspect:{loop:false,frames:[["inspect-0",260],["inspect-1",320],["observe-0",140]]},
          step:{loop:false,frames:[["step-0",100],["step-1",150],["step-2",140],["settle",130]]},
          settle:{loop:false,frames:[["step-2",120],["settle",240]]},
        },
      },
    };
  }

  function tile(ctx, x, y, w, h, color, radius = 0) {
    ctx.beginPath();
    ctx.roundRect(x, y, w, h, radius);
    ctx.fillStyle = color;
    ctx.fill();
  }

  function type(ctx, copy, x, y, size, color, weight = 500) {
    ctx.fillStyle = color;
    ctx.font = weight + " " + size + "px Segoe UI, Arial, sans-serif";
    ctx.fillText(copy, x, y);
  }

  function polygon(ctx, points, fill, stroke) {
    ctx.beginPath();
    points.forEach(([x,y], i) => i ? ctx.lineTo(x,y) : ctx.moveTo(x,y));
    ctx.closePath();
    ctx.fillStyle = fill;
    ctx.fill();
    ctx.strokeStyle = stroke;
    ctx.stroke();
  }

  function line(ctx, points, color, width = 1) {
    ctx.beginPath();
    points.forEach(([x,y], i) => i ? ctx.lineTo(x,y) : ctx.moveTo(x,y));
    ctx.strokeStyle = color;
    ctx.lineWidth = width;
    ctx.stroke();
    ctx.lineWidth = 1;
  }

  function drawFrame(ctx, sprite, width, height, t) {
    const scale = width / 960;
    ctx.setTransform(scale,0,0,scale,0,0);
    ctx.clearRect(0,0,960,height/scale);
    tile(ctx,0,0,960,540,PAPER);
    type(ctx,"LIMO CAD  /  ANNIE THE ANVIL",44,43,13,INK,750);
    type(ctx,"A width you can change",43,91,39,INK,750);
    type(ctx,"Illustrated box lesson",45,116,14,"#5e5b52",500);

    tile(ctx,44,140,872,351,INK,12);
    tile(ctx,65,162,510,303,PANEL,8);
    type(ctx,"BOX STOCK",82,187,12,LIGHT,700);

    ctx.save();
    ctx.beginPath();
    ctx.rect(65,196,510,269);
    ctx.clip();
    for(let i=0;i<14;i++){
      const x=38+i*46;
      line(ctx,[[x,429],[x+190,228]],GRID,.65);
    }
    for(let i=0;i<9;i++){
      const y=433-i*22;
      line(ctx,[[76+i*13,y],[585,y]],GRID,.65);
    }

    const take = Math.max(0, Math.min(1,(t-3.18)/.86));
    const ease = take*take*(3-2*take);
    const span = 20+5*ease;
    const z=304,x=196,k=8.5;
    const a=[x,z],b=[x+span*k,z],c=[x+span*k+75,z-57],d=[x+75,z-57];
    const down=([px,py])=>[px,py+66];
    polygon(ctx,[a,b,down(b),down(a)],"#577183","#b0c5d0");
    polygon(ctx,[b,c,down(c),down(b)],"#3e5869","#b0c5d0");
    polygon(ctx,[a,b,c,d],"#778d9d","#d1dce0");
    line(ctx,[a,b],"#ffb37b",3);
    const tick=23;
    line(ctx,[[a[0],a[1]+2],[a[0],a[1]+tick],[b[0],b[1]+tick],[b[0],b[1]+2]],"#ffb37b",1.5);
    type(ctx,Math.round(span)+" mm",x+span*k/2-23,z+tick-6,17,"#ffe0bd",700);

    const walk=Math.max(0,Math.min(1,(t-2.32)/.65));
    const walkEase=walk*walk*(3-2*walk);
    const step=Math.sin(walk*Math.PI*2);
    const lift=Math.abs(step)*3.5;
    character(ctx,sprite,123+18*walkEase,460,133,step*3.4,lift);
    ctx.restore();

    const phase=t<2.26?0:t<4.72?1:2;
    const messages=[
      ["Find the width",["Box stock is 20 by 20 mm.","Its width has no driving length."]],
      ["Try 25 mm",["Add a driving width dimension.","Preview the change."]],
      ["Check the result",["Width is now 25 mm.","Here the other side stays 20 mm."]],
    ];
    type(ctx,messages[phase][0],616,220,25,LIGHT,720);
    messages[phase][1].forEach((s,i)=>type(ctx,s,616,260+24*i,15,"#bacad2"));
    tile(ctx,616,326,247,1,"#506471");
    const rows=[["Width",Math.round(span)+" mm"],["Other side","20 mm"],["Extrusion depth","10 mm"]];
    rows.forEach(([label,value],i)=>{
      const y=356+32*i;
      type(ctx,label,617,y,14,"#bacad2");
      type(ctx,value,805,y,16,i===0?"#ffb37b":LIGHT,700);
    });
    type(ctx,"Illustrated preview / independent sides",45,520,13,INK,640);
  }

  function paletteForGif() {
    const ramp=[0,51,102,153,204,255], entries=[];
    for(const red of ramp)for(const green of ramp)for(const blue of ramp)entries.push([red,green,blue]);
    const studio=["202a33","f4e3c8","d96a38","364956","283744","e8eef0","577183","3e5869","778d9d",
      "b0c5d0","d1dce0","ffb37b","ffe0bd","bacad2","506471","5e5b52"];
    for(const color of studio)entries.push([0,2,4].map(i=>parseInt(color.slice(i,i+2),16)));
    while(entries.length<256){
      const v=10+(entries.length-231)*9;
      entries.push([v,v,v]);
    }
    return entries;
  }

  function gifEncoder(width, height) {
    const palette=paletteForGif(), cache=new Int16Array(32768).fill(-1);
    const pieces=[], word=n=>[n&255,n>>8&255];
    let chunks=[];
    function bytes(...values){chunks.push(...values);}
    function flush(){pieces.push(Uint8Array.from(chunks));chunks=[];}
    bytes(...[71,73,70,56,57,97],...word(width),...word(height),247,0,0);
    for(const rgb of palette)bytes(...rgb);
    // Infinite loop, little-endian repeat count zero.
    bytes(33,255,11,78,69,84,83,67,65,80,69,50,46,48,3,1,0,0,0);
    flush();

    function indices(rgba) {
      const result=new Uint8Array(width*height);
      for(let i=0,j=0;i<rgba.length;i+=4,j++){
        const r=rgba[i],g=rgba[i+1],b=rgba[i+2];
        const key=(r>>3)*1024+(g>>3)*32+(b>>3);
        let chosen=cache[key];
        if(chosen===-1){
          let distance=Infinity;
          for(let p=0;p<256;p++){
            const [pr,pg,pb]=palette[p];
            const score=(pr-r)**2+(pg-g)**2+(pb-b)**2;
            if(score<distance){distance=score;chosen=p;}
          }
          cache[key]=chosen;
        }
        result[j]=chosen;
      }
      return result;
    }

    function compress(values) {
      const codes=new Map(), output=[];
      let next=258, size=9, carry=0, bits=0;
      const write=n=>{
        carry|=n<<bits;bits+=size;
        while(bits>=8){output.push(carry&255);carry>>>=8;bits-=8;}
      };
      write(256);
      let prefix=values[0];
      for(let i=1;i<values.length;i++){
        const symbol=values[i], key=prefix*256+symbol, found=codes.get(key);
        if(found!==undefined){prefix=found;continue;}
        write(prefix);
        if(next===4096){
          write(256);codes.clear();next=258;size=9;
        }else{
          if(next===1<<size)size++;
          codes.set(key,next++);
        }
        prefix=symbol;
      }
      write(prefix);
      if(next===1<<size&&size<12)size++;
      write(257);
      if(bits)output.push(carry&255);
      return output;
    }

    return {
      frame(rgba, centiseconds) {
        bytes(33,249,4,4,...word(centiseconds),0,0,44,0,0,0,0,...word(width),...word(height),0,8);
        const compressed=compress(indices(rgba));
        for(let i=0;i<compressed.length;i+=255){
          const block=compressed.slice(i,i+255);
          bytes(block.length,...block);
        }
        bytes(0);
        flush();
      },
      blob(){return new Blob([...pieces,Uint8Array.of(59)],{type:"image/gif"});},
    };
  }

  const dataUrl=blob=>new Promise((resolve,reject)=>{
    const reader=new FileReader();
    reader.onload=()=>resolve(reader.result);
    reader.onerror=reject;
    reader.readAsDataURL(blob);
  });

  async function record(element, sprite, audioData, mimeType) {
    const sound=new AudioContext();
    await sound.resume();
    const array=Uint8Array.from(atob(audioData), c=>c.charCodeAt(0));
    const track=await sound.decodeAudioData(array.buffer);
    const source=sound.createBufferSource();
    source.buffer=track;
    const mixer=sound.createMediaStreamDestination();
    source.connect(mixer);

    const screen=element.captureStream(15);
    const stream=new MediaStream([...screen.getVideoTracks(),...mixer.stream.getAudioTracks()]);
    const recorder=new MediaRecorder(stream,{mimeType,
      videoBitsPerSecond:780000,audioBitsPerSecond:64000});
    const chunks=[];
    recorder.ondataavailable=e=>{if(e.data.size)chunks.push(e.data);};
    const stopped=new Promise((resolve,reject)=>{
      recorder.onstop=resolve;
      recorder.onerror=reject;
    });
    const ctx=element.getContext("2d");
    recorder.start();
    source.start(sound.currentTime+0.08);
    const start=performance.now()+80;
    await new Promise(resolve=>{
      const timer=setInterval(()=>{
        const t=Math.max(0,(performance.now()-start)/1000);
        drawFrame(ctx,sprite,element.width,element.height,t);
        if(t>=DURATION){clearInterval(timer);resolve();}
      },1000/15);
    });
    recorder.stop();
    await stopped;
    stream.getTracks().forEach(track=>track.stop());
    await sound.close();
    return dataUrl(new Blob(chunks,{type:recorder.mimeType}));
  }

  window.exportAnnie = async ({image,audio,motionOnly=false}) => {
    const sprite=new Image();
    sprite.src=image;
    await sprite.decode();
    const game=atlas(sprite);
    if(motionOnly)return {game};

    const hero=canvas(960,540);
    const ctx=hero.getContext("2d");
    drawFrame(ctx,sprite,960,540,1.54);
    const before=hero.toDataURL("image/png");
    drawFrame(ctx,sprite,960,540,6.20);
    const after=hero.toDataURL("image/png");

    const mini=canvas(640,360);
    const m=mini.getContext("2d",{willReadFrequently:true});
    const gif=gifEncoder(640,360);
    for(let i=0;i<58;i++){
      drawFrame(m,sprite,640,360,i/8);
      gif.frame(m.getImageData(0,0,640,360).data,i%2===0?12:13);
    }
    drawFrame(ctx,sprite,960,540,0);
    const video=await record(hero,sprite,audio,"video/webm;codecs=vp9,opus");
    const mobileType="video/mp4;codecs=avc1.42001f,mp4a.40.2";
    if (!MediaRecorder.isTypeSupported(mobileType)) {
      throw new Error("Export requires a browser with H.264 and AAC encoding");
    }
    drawFrame(ctx,sprite,960,540,0);
    const mobile=await record(hero,sprite,audio,mobileType);
    return {game,before,after,gif:await dataUrl(gif.blob()),video,mobile};
  };
})();
