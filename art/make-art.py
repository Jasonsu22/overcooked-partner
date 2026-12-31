#!/usr/bin/env python3
"""Draws logo.svg and hero-{en,zh}-{light,dark}.svg for the READMEs. Run it again after changing a text here."""
import os
D=os.path.dirname(os.path.abspath(__file__))+"/"; O,G="#F16E22","#2E9E5B"
def hat(x,y,s,c): return f'<g transform="translate({x} {y}) scale({s})"><path d="M-22 10 V-4 C-40 -8 -38 -34 -18 -32 C-12 -46 12 -46 18 -32 C38 -34 40 -8 22 -4 V10 Z" fill="#FFF" stroke="{c}" stroke-width="3.5" stroke-linejoin="round"/><path d="M-22 2 H22" stroke="{c}" stroke-width="3"/></g>'
def chef(x,y,c,ink,skin): return f'''<g transform="translate({x} {y})"><path d="M-46 92 C-46 44 -28 30 0 30 C28 30 46 44 46 92 Z" fill="#FFF" stroke="{ink}" stroke-width="3.5"/><path d="M-13 32 L0 48 L13 32 Z" fill="{c}"/><circle cx="0" cy="58" r="3" fill="{ink}"/><circle cx="0" cy="72" r="3" fill="{ink}"/><circle cx="0" cy="4" r="29" fill="{skin}" stroke="{ink}" stroke-width="3.5"/><circle cx="-10" cy="4" r="3.4" fill="{ink}"/><circle cx="10" cy="4" r="3.4" fill="{ink}"/><path d="M-9 14 Q0 22 9 14" fill="none" stroke="{ink}" stroke-width="3" stroke-linecap="round"/>{hat(0,-28,1,ink)}</g>'''
def bubble(x,y,w,name,text,c,card,ink,left,delay): 
    tail=f"M{x+34} {y+58} l-6 20 l24 -20 Z" if left else f"M{x+w-34} {y+58} l6 20 l-24 -20 Z"
    return f'<g class="b" style="animation-delay:{delay}s"><path d="{tail}" fill="{card}"/><rect x="{x}" y="{y}" width="{w}" height="60" rx="16" fill="{card}"/><text x="{x+20}" y="{y+37}" font-size="18" fill="{ink}"><tspan font-weight="700" fill="{c}">{name}</tspan>  {text}</text></g>'
T={"en":(["Me","Grab me a cucumber!"],["XiaoZhi","On it. My knife is faster than my mouth."],["XiaoZhi","You went quiet. Did you forget me?"],"You and an AI chef cook together and talk to each other"),
   "zh":(["我","给我拿根黄瓜！"],["小智","来啦，刀比我的嘴还快。"],["小智","你怎么不说话？把我忘啦？"],"你和 AI 厨师一起做菜、一起聊天")}
for lang,(a,b,c,label) in T.items():
    for mode in("light","dark"):
        dark=mode=="dark"; bg,floor,ink,card,txt,top,front=("#1F1B2A","#2A2438","#14111C","#38304A","#F5EEE3","#8A5A36","#6B4226") if dark else ("#FFF4E1","#FFE6C4","#2B2433","#FFFFFF","#2B2433","#D9935A","#B9713C")
        W={"en":(300,470,410),"zh":(270,330,345)}[lang]
        s=f'''<svg xmlns="http://www.w3.org/2000/svg" width="880" height="440" viewBox="0 0 880 440" role="img" aria-label="{label}">
<style>text{{font-family:-apple-system,BlinkMacSystemFont,'Segoe UI','PingFang SC','Hiragino Sans GB','Microsoft YaHei','Noto Sans CJK SC',sans-serif}} .b{{animation:say 9s ease-in-out infinite both}} @keyframes say{{0%{{opacity:0;transform:translateY(8px)}}6%{{opacity:1;transform:none}}88%{{opacity:1;transform:none}}96%,100%{{opacity:0}}}} .s{{animation:steam 3s ease-in-out infinite}} @keyframes steam{{50%{{opacity:.25;transform:translateY(-6px)}}}} @media (prefers-reduced-motion:reduce){{*{{animation:none!important}}}}</style>
<rect width="880" height="440" rx="22" fill="{bg}"/><rect y="352" width="880" height="88" fill="{floor}"/><rect y="352" width="880" height="66" fill="{floor}"/>
{chef(215,236,G,ink,"#F3C9A4")}{chef(665,236,O,ink,"#F0B98C")}
<rect x="70" y="296" width="740" height="26" rx="8" fill="{top}"/><rect x="82" y="320" width="716" height="76" rx="6" fill="{front}"/><path d="M320 320 V396 M560 320 V396" stroke="{top}" stroke-width="4"/>
<rect x="128" y="286" width="100" height="12" rx="5" fill="#F1D9B5" stroke="{ink}" stroke-width="2.5"/><rect x="146" y="274" width="54" height="13" rx="6.5" fill="{G}" stroke="{ink}" stroke-width="2.5"/>
<g><path class="s" d="M424 236 q-8 -10 0 -20 M444 232 q-8 -10 0 -20 M464 236 q-8 -10 0 -20" fill="none" stroke="{txt}" stroke-opacity=".55" stroke-width="4" stroke-linecap="round"/><rect x="404" y="250" width="80" height="46" rx="8" fill="#8B93A5" stroke="{ink}" stroke-width="3"/><path d="M396 250 H492 M388 266 H404 M484 266 H500" stroke="{ink}" stroke-width="5" stroke-linecap="round"/></g>
<ellipse cx="640" cy="290" rx="44" ry="9" fill="#FFF" stroke="{ink}" stroke-width="2.5"/><rect x="616" y="272" width="22" height="14" rx="4" fill="#FFF" stroke="{ink}" stroke-width="2"/><rect x="644" y="272" width="22" height="14" rx="4" fill="#FFF" stroke="{ink}" stroke-width="2"/><path d="M616 276 h22 M644 276 h22" stroke="{O}" stroke-width="5"/>
{bubble(44,30,W[0],a[0],a[1],G,card,txt,True,0)}{bubble(840-W[1],30,W[1],b[0],b[1],O,card,txt,False,1.4)}{bubble(300,102,W[2],c[0],c[1],O,card,txt,False,3.6)}
</svg>
'''; open(D+f"hero-{lang}-{mode}.svg","w").write(s)
open(D+"logo.svg","w").write(f'<svg xmlns="http://www.w3.org/2000/svg" width="128" height="128" viewBox="0 0 128 128" role="img" aria-label="Overcooked Partner"><rect width="128" height="128" rx="30" fill="{O}"/><path d="M34 100 l-8 18 l26 -14 Z" fill="#FFF"/><rect x="20" y="62" width="88" height="44" rx="16" fill="#FFF"/><circle cx="46" cy="84" r="6" fill="{O}"/><circle cx="64" cy="84" r="6" fill="{O}"/><circle cx="82" cy="84" r="6" fill="{O}"/>{hat(64,50,.98,"#2B2433")}</svg>\n')
