import json
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

def sse(obj): return ("data: "+json.dumps(obj,separators=(',',':'))+"\n\n").encode()
class H(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_POST(self):
        if not self.path.startswith('/v1beta/models/gemini-mock:streamGenerateContent'):
            self.send_response(404); self.end_headers(); return
        n=int(self.headers.get('content-length','0'))
        body=json.loads(self.rfile.read(n))
        saw_tool=False
        for m in body.get('contents',[]):
            if any('functionResponse' in p for p in m.get('parts',[])): saw_tool=True
        if not saw_tool:
            events=[{'candidates':[{'content':{'role':'model','parts':[{'functionCall':{'name':'write_file','args':{'path':'gem.txt','content':'hello from gemini'}}}]},'finishReason':'STOP'}],'usageMetadata':{'promptTokenCount':12,'candidatesTokenCount':5}}]
        else:
            events=[
              {'candidates':[{'content':{'role':'model','parts':[{'text':'gemini '}]}}]},
              {'candidates':[{'content':{'role':'model','parts':[{'text':'done'}]},'finishReason':'STOP'}],'usageMetadata':{'promptTokenCount':22,'candidatesTokenCount':4}},
            ]
        payload=b''.join(sse(x) for x in events)
        self.send_response(200)
        self.send_header('content-type','text/event-stream')
        self.send_header('content-length',str(len(payload)))
        self.end_headers(); self.wfile.write(payload)
ThreadingHTTPServer(('127.0.0.1',18233),H).serve_forever()
