"""Run with the test launcher in an ephemeral, private network namespace."""
import base64,http.client,http.server,json,os,secrets,subprocess,sys,threading,time
class Page(http.server.BaseHTTPRequestHandler):
 def do_GET(self):
  self.send_response(200)
  self.send_header('Content-Type','text/html')
  self.end_headers()
  self.wfile.write(b'''<title>Isolated</title><button onclick="this.textContent='clicked'">Run</button><input><p></p><script>document.querySelector('p').textContent=localStorage.visited||'first';localStorage.visited='again'</script>''')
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
def tool(name,**args):
 res=req('/mcp',dict(jsonrpc='2.0',id=1,method='tools/call',params=dict(name='browser_'+name,arguments=args)),Authorization='Bearer '+token)['result']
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
 ref=next(n for n in tool('snapshot')['nodes'] if n['role']=='button')['ref']
 tool('activate',ref=ref)
 waitfor('clicked')
 call('viewport',width=390,height=760,mobile=True)
 assert base64.b64decode(call('frame')['image']).startswith(b'\xff\xd8')
 time.sleep(.35)
 shot=call('frame')
 assert call('frame',stamp=shot['stamp'])['image'] is None
 print('PASS MCP, AX, click, mobile JPEG, duplicate suppression',flush=True)
 normal=call('state')['active']
 call('incognito',url=u)
 waitfor('first')
 s=call('state')
 assert len(s['tabs'])==2 and next(t for t in s['tabs'] if t['id']==s['active'])['private']
 call('close',id=s['active'])
 time.sleep(.2)
 call('switch',id=normal)
 waitfor('clicked')
 call('sleep')
 assert call('state')['tabs']==[]
 call('new',url=u)
 waitfor('again')
 print('PASS isolated context, switch, close, persistence',flush=True)
 time.sleep(12)
 assert not call('state')['tabs']
 req('/api/logout')
 req('/api/call',{},401)
 print('PASS idle shutdown and logout')
finally:
 proc.terminate();proc.wait(timeout=12)
