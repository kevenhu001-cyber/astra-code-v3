import json
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

def sse(obj):
    return ("data: "+json.dumps(obj,separators=(',',':'))+"\n\n").encode()

class H(BaseHTTPRequestHandler):
    def log_message(self,*a): pass
    def do_POST(self):
        n=int(self.headers.get('content-length','0'))
        body=json.loads(self.rfile.read(n))
        saw_tool=any(m.get('role')=='tool' for m in body.get('messages',[]))
        if not saw_tool:
            events=[{"id":"x","object":"chat.completion.chunk","choices":[{"index":0,"delta":{"tool_calls":[{"index":0,"id":"call1","type":"function","function":{"name":"write_file","arguments":"{\"path\":\"hello.txt\",\"content\":\"hello from integration\"}"}}]},"finish_reason":"tool_calls"}],"usage":{"prompt_tokens":10,"completion_tokens":5}}]
        else:
            events=[
              {"id":"x","object":"chat.completion.chunk","choices":[{"index":0,"delta":{"content":"hello "},"finish_reason":None}]},
              {"id":"x","object":"chat.completion.chunk","choices":[{"index":0,"delta":{"content":"done"},"finish_reason":"stop"}],"usage":{"prompt_tokens":20,"completion_tokens":4}},
            ]
        payload=b''.join(sse(x) for x in events)+b'data: [DONE]\n\n'
        self.send_response(200)
        self.send_header('content-type','text/event-stream')
        self.send_header('content-length',str(len(payload)))
        self.end_headers()
        self.wfile.write(payload)

ThreadingHTTPServer(('127.0.0.1',18231),H).serve_forever()
