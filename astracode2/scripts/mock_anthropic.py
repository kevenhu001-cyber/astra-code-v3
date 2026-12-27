import json
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

def sse(event,obj):
    return ("event: "+event+"\ndata: "+json.dumps(obj,separators=(',',':'))+"\n\n").encode()

def emit(events):
    return b''.join(sse(k,v) for k,v in events)

class H(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_POST(self):
        if self.path != '/v1/messages':
            self.send_response(404); self.end_headers(); return
        n=int(self.headers.get('content-length','0'))
        body=json.loads(self.rfile.read(n))
        saw_tool=False
        for m in body.get('messages',[]):
            c=m.get('content')
            if isinstance(c,list) and any(x.get('type')=='tool_result' for x in c): saw_tool=True
        if not saw_tool:
            events=[
              ('message_start',{'type':'message_start','message':{'usage':{'input_tokens':11,'output_tokens':0}}}),
              ('content_block_start',{'type':'content_block_start','index':0,'content_block':{'type':'tool_use','id':'toolu_1','name':'write_file','input':{}}}),
              ('content_block_delta',{'type':'content_block_delta','index':0,'delta':{'type':'input_json_delta','partial_json':'{"path":"anth.txt","content":"hello from'}}),
              ('content_block_delta',{'type':'content_block_delta','index':0,'delta':{'type':'input_json_delta','partial_json':' anthropic"}'}}),
              ('content_block_stop',{'type':'content_block_stop','index':0}),
              ('message_delta',{'type':'message_delta','delta':{'stop_reason':'tool_use'},'usage':{'output_tokens':6}}),
              ('message_stop',{'type':'message_stop'}),
            ]
        else:
            events=[
              ('message_start',{'type':'message_start','message':{'usage':{'input_tokens':21,'output_tokens':0}}}),
              ('content_block_start',{'type':'content_block_start','index':0,'content_block':{'type':'text','text':''}}),
              ('content_block_delta',{'type':'content_block_delta','index':0,'delta':{'type':'text_delta','text':'anthropic '}}),
              ('content_block_delta',{'type':'content_block_delta','index':0,'delta':{'type':'text_delta','text':'done'}}),
              ('content_block_stop',{'type':'content_block_stop','index':0}),
              ('message_delta',{'type':'message_delta','delta':{'stop_reason':'end_turn'},'usage':{'output_tokens':4}}),
              ('message_stop',{'type':'message_stop'}),
            ]
        payload=emit(events)
        self.send_response(200)
        self.send_header('content-type','text/event-stream')
        self.send_header('content-length',str(len(payload)))
        self.end_headers()
        self.wfile.write(payload)

ThreadingHTTPServer(('127.0.0.1',18232),H).serve_forever()
