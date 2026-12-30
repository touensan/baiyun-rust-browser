"""Run with the test launcher in an ephemeral, private network namespace."""
import base64,http.client,http.server,json,os,secrets,subprocess,sys,threading,time
class Page(http.server.BaseHTTPRequestHandler):
 def do_GET(self):
  self.send_response(200)
  self.send_header('Content-Type','text/html')
  self.end_headers()
  if self.path=='/popup':
   self.wfile.write(b"""<input type=file onchange="parent.document.querySelector('aside').textContent=this.files[0].name+' nested'">""")
   return
  self.wfile.write(b'''<title>Isolated</title><button onclick="this.textContent='clicked'">Run</button><input type=password><input type=file onchange="document.querySelector('aside').textContent='attached'"><aside></aside><a download="file.txt" href="data:text/plain,ok">Save</a><script>window.ondragover=e=>e.preventDefault();window.ondrop=e=>{e.preventDefault();if(e.dataTransfer.files.length)document.querySelector('aside').textContent='dropped'}</script><style>@keyframes slide{to{transform:translateX(900px)}}strong{display:block;width:60px;background:red;animation:slide 1s infinite alternate}</style><strong>Motion</strong><p></p><script>document.querySelector('p').textContent=localStorage.visited||'first';localStorage.visited='again'</script><iframe src=/popup></iframe>''')
 def log_message(self,*args):pass
site=http.server.HTTPServer(('127.0.0.1',9876),Page)
threading.Thread(target=site.serve_forever,daemon=True).start()
password,token=secrets.token_hex(18),secrets.token_hex(20)
proc=subprocess.Popen([sys.argv[1]],env=dict(os.environ,BROWSER_PASSWORD=password,BROWSER_TOKEN=token,DATA_DIR='/tmp',PORT='8787',BROWSER_IDLE_SECONDS='10'))
cookie=''
def req(path,body={},status=200,**headers):
 global cookie
 c=http.client.HTTPConnection('127.0.0.1',8787,timeout=22)
 c.request('POST',path,json.dumps(body),{'Content-Type':'application/json','Cookie':cookie,**headers})
 r=c.getresponse()
 data=r.read()
 if r.getheader('set-cookie'):cookie=r.getheader('set-cookie').split(';')[0]
 assert r.status==status,(r.status,data[:200])
 c.close()
 return json.loads(data or '{}')
def call(op,**kw):return req('/api/call',dict(op=op,**kw))
def tool(method,**args):
 res=req('/mcp',dict(jsonrpc='2.0',id=1,method='tools/call',params=dict(name='browser_'+method,arguments=args)),Authorization='Bearer '+token)['result']
 assert not res.get('isError'),res
 return json.loads(res['content'][0]['text'])
def waitfor(text):
 for _ in range(50):
  if text in call('text')['text']:return
  time.sleep(.1)
 raise AssertionError(text)
try:
 time.sleep(.25)
 req('/api/call',{},401)
 req('/api/login',{},401)
 req('/api/login',dict(password=password),403,Origin='https://invalid.example')
 req('/api/login',dict(password=password))
 req('/mcp',{},401)
 req('/api/call',dict(op='new',url='file:///etc/hosts'),400)
 for _ in range(900):
  engine=call('state')['engine']
  if engine['state']!='installing':break
  time.sleep(.25)
 assert engine['state']=='ready',engine
 assert call('state')['tabs']==[]
 print('PASS engine ready',flush=True)
 print('PASS login, origin, bearer, protocol checks',flush=True)
 u='http://127.0.0.1:9876/'
 tool('navigate',url=u)
 waitfor('first')
 import pathlib
 tool('viewport',width=1440,height=1080)
 assert base64.b64decode(call('png')['image'])[1:4]==b'PNG'
 f=dict(kind='uploads',name='demo.zip')
 req('/api/call',dict(op='upload',kind='uploads',name='../bad',data='YQ==',offset=0,final=True),400)
 tool('upload',**f,offset=0,data='YQ==',final=False)
 req('/api/call',dict(op='upload',**f,offset=2,data='Yg==',final=True),400)
 tool('upload',**f,offset=1,data='Yg==',final=True)
 assert tool('readFile',**f,offset=0)['data']=='YWI='
 tool('attach',name='demo.zip',index=0)
 waitfor('attached')
 tool('drop',name='demo.zip',x=680,y=380)
 waitfor('dropped')
 tool('downloads',enabled=True)
 tool('activate',ref=next(n for n in tool('snapshot')['nodes'] if n['name']=='Save')['ref'])
 for _ in range(50):
  if any(i['kind']=='downloads' and not i['partial'] for i in tool('files')['files']):break
  time.sleep(.1)
 else:raise AssertionError('download')
 tool('downloads',enabled=False)
 for name,confirmed in [('file.txt',False),('../file.txt',True),('file.crdownload',True)]:
  req('/api/call',dict(op='reuse',name=name,confirmed=confirmed),400)
 assert tool('reuse',name='file.txt',confirmed=True)['size']==2
 req('/api/call',dict(op='reuse',name='file.txt',confirmed=True),400)
 tool('attach',name='file.txt',index=1)
 waitfor('file.txt nested')
 assert tool('readFile',kind='uploads',name='file.txt',offset=0)['data']=='b2s='
 print('PASS reuse and nested same-origin upload',flush=True)
 print('PASS PNG and file transfers',flush=True)
 for rate in [60,30]:
  r=tool('record',fps=rate,mask='0,0,40,40',pointer=rate==60,ripple=rate!=60,highlight=rate==60,typing=rate!=60)
  time.sleep(.4)
  tool('click',x=83,y=35)
  time.sleep(.55)
  tool('pause')
  tool('move',x=555,y=444)
  time.sleep(.4)
  tool('resume')
  time.sleep(1.1)
  end=tool('stop')
  print('CAPTURE',end,flush=True)
  video='/tmp/recordings/'+r['name']
  meta=json.loads(subprocess.check_output(['ffprobe','-v','error','-select_streams','v','-show_entries','stream=width,height,r_frame_rate,duration','-of','json',video+'.mp4']))['streams'][0]
  print(meta,flush=True)
  assert (meta['width'],meta['height'],meta['r_frame_rate'])==(1440,1080,str(rate)+'/1')
  assert abs(float(meta['duration'])-end['ms']/1000)<.1
  assert end['frames']>5
  log=open(video+'.jsonl').read()
  assert 'http' not in log and '"op":"click"' in log and '"op":"move"' not in log
  pixel=subprocess.check_output(['ffmpeg','-loglevel','error','-i',video+'.mp4','-frames:v','1','-vf','crop=10:10:0:0','-pix_fmt','rgb24','-f','rawvideo','-'])
  assert max(pixel)<20
  rgb=subprocess.check_output(['ffmpeg','-loglevel','error','-ss','0.9','-i',video+'.mp4','-frames:v','1','-vf','crop=30:30:68:20','-pix_fmt','rgb24','-f','rawvideo','-'])
  assert any(b>160 and b-r>80 for r,b in zip(rgb[0::3],rgb[2::3]))==(rate==60), 'pointer setting mismatch'
  print('PASS recording, pause, mask, timeline',flush=True)
 tool('removeFile',**f)
 req('/api/logout')
 req('/api/call',{},401)
finally:
 proc.terminate();proc.wait(timeout=12)
