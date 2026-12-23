import json,sys,http.server
log=open(sys.argv[2],'a')
class H(http.server.BaseHTTPRequestHandler):
    protocol_version='HTTP/1.1'
    def log_message(self,*a): pass
    def do_HEAD(self): self.send_response(200); self.send_header('content-length','0'); self.end_headers()
    do_GET=do_HEAD
    def do_POST(self):
        n=int(self.headers.get('content-length') or 0); b=self.rfile.read(n)
        log.write(json.dumps({"path":self.path,"body":b.decode(errors='replace')})+"\n"); log.flush()
        if '/messages' not in self.path or 'count_tokens' in self.path:
            r=b'{"input_tokens":1}'; self.send_response(200); self.send_header('content-type','application/json'); self.send_header('content-length',str(len(r))); self.end_headers(); self.wfile.write(r); return
        m=json.loads(b).get('model','m')
        ev=[("message_start",{"type":"message_start","message":{"id":"msg_1","type":"message","role":"assistant","model":m,"content":[],"stop_reason":None,"stop_sequence":None,"usage":{"input_tokens":5,"output_tokens":1,"cache_read_input_tokens":0,"cache_creation_input_tokens":0}}}),
        ("content_block_start",{"type":"content_block_start","index":0,"content_block":{"type":"text","text":""}}),
        ("content_block_delta",{"type":"content_block_delta","index":0,"delta":{"type":"text_delta","text":"local answer"}}),
        ("content_block_stop",{"type":"content_block_stop","index":0}),
        ("message_delta",{"type":"message_delta","delta":{"stop_reason":"end_turn","stop_sequence":None},"usage":{"output_tokens":3}}),
        ("message_stop",{"type":"message_stop"})]
        r="".join(f"event: {k}\ndata: {json.dumps(v)}\n\n" for k,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(r))); self.end_headers(); self.wfile.write(r)
http.server.ThreadingHTTPServer(('127.0.0.1',int(sys.argv[1])),H).serve_forever()
