import json,sys,http.server
log=open(sys.argv[2],'a')
class H(http.server.BaseHTTPRequestHandler):
    protocol_version='HTTP/1.1'
    def log_message(self,*a): pass
    def do_GET(self):
        r=b'{"models":[],"data":[]}'; self.send_response(200); self.send_header('content-type','application/json'); self.send_header('content-length',str(len(r))); self.end_headers(); self.wfile.write(r)
    def do_POST(self):
        n=int(self.headers.get('content-length') or 0); b=self.rfile.read(n).decode(errors='replace')
        log.write(json.dumps({"path":self.path,"body":b})+"\n"); log.flush()
        if 'Q_FAIL' in b:
            r=b'{"error":{"message":"bad request here","type":"invalid_request_error"}}'; self.send_response(400); self.send_header('content-length',str(len(r))); self.end_headers(); self.wfile.write(r); return
        def msg(t,ph,i):
            m={"type":"message","role":"assistant","id":f"msg_{i}","content":[{"type":"output_text","text":t}]}
            if ph: m["phase"]=ph
            return ("response.output_item.done",{"type":"response.output_item.done","output_index":i,"item":m})
        last=b[-3000:]
        ph = [] if 'Q_NOPHASE' in b else ["commentary","final_answer"]
        items=[msg("looking","commentary",0),msg("done","final_answer",1)] if ph else [msg("plain",None,0)]
        ev=[("response.created",{"type":"response.created","response":{"id":"r1"}})]+items+[("response.completed",{"type":"response.completed","response":{"id":"r1","output":[],"usage":{"input_tokens":5,"input_tokens_details":{"cached_tokens":2},"output_tokens":3,"output_tokens_details":{"reasoning_tokens":0},"total_tokens":8}}})]
        r="".join(f"event: {k}\ndata: {json.dumps(v)}\n\n" for k,v in ev).encode()
        self.send_response(200); self.send_header('content-type','text/event-stream'); self.send_header('content-length',str(len(r))); self.end_headers(); self.wfile.write(r)
http.server.ThreadingHTTPServer(('127.0.0.1',int(sys.argv[1])),H).serve_forever()
