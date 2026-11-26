"""Serve an isolated simulator deep-link fixture. Use only with a fresh QA simulator."""
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import urlsplit

DIST = Path(__file__).resolve().parents[1] / "dist"
SCRIPT = r"""
const url = new URL(location.href);
if (!window.__TAURI_INTERNALS__) throw Error("Native Tauri runtime required");
if (!url.searchParams.has('issue')) history.replaceState(null,'','/?issue=8314');
localStorage.setItem('prism-onboarded','yes');
localStorage.setItem('prism-nickname','검증용');
localStorage.setItem('prism-consented','yes');
const realFetch = window.fetch.bind(window);
const article={id:14,title:'모의 기사',url:'https://example.org/article',provider:'모의 매체',category:'경제',published_at:'2026-11-26',summary:null,ai_generated:false,summary_model:null};
const issue={id:8314,title:'모의 예산 이슈',category:'경제',updated_at:1,articles:[article],briefing:null,ai_generated:false,summary:null,summary_model:null,comment_count:0};
window.fetch=(input,init)=>{
  const u=new URL(typeof input==='string'?input:input.url,location.href);
  if(u.pathname.startsWith('/v1/')){
    const p=u.pathname;
    return Promise.resolve(Response.json(p==='/v1/issues/8314'?issue:p==='/v1/auth/anonymous'?{token:'simulator-fixture'}:p==='/v1/home'?{items:[issue],snapshot_at:1,new_issue_count:0}:{items:[]}));
  }
  if (['https:','http:'].includes(u.protocol) && !['localhost','127.0.0.1','ipc.localhost'].includes(u.hostname)) return Promise.reject(Error('offline fixture'));
  return realFetch(input,init);
};
let copied='';
Object.defineProperty(navigator,'clipboard',{configurable:true,value:{writeText:async text=>{copied=text;}}});
const find=label=>[...document.querySelectorAll('button')].find(el=>el.textContent.trim()===label);
const wait=async predicate=>{for(let i=0;i<100;i++){if(predicate())return;await new Promise(r=>setTimeout(r,100));}throw Error('timeout');};
(async()=>{
  await wait(()=>document.querySelector('.briefing-title')?.textContent===issue.title);
  if (!sessionStorage.getItem('route-smoke-refresh')) {sessionStorage.setItem('route-smoke-refresh','1');location.reload();return;}
  find('주소 복사').click();
  await wait(()=>copied==='https://wprism.bdev.io/?issue=8314');
  document.querySelector('.briefing-tabs button:nth-child(2)').click();
  await wait(()=>location.search==='?issue=8314&tab=comments');
  history.back();
  await wait(()=>document.querySelector('.briefing-title')?.textContent===issue.title && location.search==='?issue=8314');
  sessionStorage.removeItem('route-smoke-refresh');
  await realFetch('/native-route-pass');
})().catch(()=>realFetch('/native-route-fail'));
"""


class Handler(SimpleHTTPRequestHandler):
    def do_GET(self):
        # Tauri's local dev proxy appends asset paths to the configured devUrl.
        self.path = self.path.removeprefix("/?prism-frame=briefing-collapsed")
        path = urlsplit(self.path).path
        if path in ("", "/", "/index.html"):
            html = (DIST / "index.html").read_text().replace("<head>", '<head><script src="/native-qa.js"></script>')
            self.reply("text/html; charset=utf-8", html.encode())
        elif path == "/native-qa.js":
            self.reply("application/javascript; charset=utf-8", SCRIPT.encode())
        elif path in ("/native-route-pass", "/native-route-fail"):
            self.reply("text/plain", b"recorded")
        else:
            super().do_GET()

    def reply(self, mime, data):
        self.send_response(200)
        self.send_header("Content-Type", mime)
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)


if __name__ == "__main__":
    from functools import partial
    ThreadingHTTPServer(("127.0.0.1", 1458), partial(Handler, directory=DIST)).serve_forever()
