#!/usr/bin/env python3
"""Measure cached builds and source/header invalidation against a previous checkout."""
import argparse,hashlib,json,os,random,subprocess,time
from pathlib import Path
root=Path(__file__).resolve().parent.parent
parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument('--baseline', type=Path, required=True)
parser.add_argument('--output', type=Path, default=root/'target/audit/build-results')
args=parser.parse_args()
raw=args.output.resolve()
raw.mkdir(parents=True, exist_ok=True)
variants={'parent':args.baseline.resolve(),'audited':root}
result={'profile':'release; default incremental code generation disabled','no_op':{x:[] for x in variants},'touch_main':{x:[] for x in variants},'header_checks':[],'warmup':[]}

def run(label,name,extra_env=None):
    cwd=variants[label]
    target=root/'target/audit'/('head' if label=='audited' else 'parent')
    cmd=['cargo','build','--locked','--release','-p','espanso','--no-default-features','--features','modulo,vendored-tls','--target-dir',str(target)]
    start=time.perf_counter()
    with (raw/(name+'.log')).open('w') as log:
        p=subprocess.run(cmd,cwd=cwd,stdout=log,stderr=subprocess.STDOUT,env=dict(os.environ,**(extra_env or {})))
    row={'command':cmd,'cwd':str(cwd),'elapsed_s':time.perf_counter()-start,'exit_code':p.returncode,'log':name+'.log'}
    if p.returncode: raise RuntimeError(row)
    return row

def save():
    (raw/'build-benchmark.json').write_text(json.dumps(result,indent=2)+'\n')

result['warmup'].append(run('audited','build-cache-fix-warmup'))
save()
order=list(variants)*5;random.Random(42).shuffle(order)
for i,label in enumerate(order):
    result['no_op'][label].append(run(label,f'build-noop-{label}-{i}',{'CARGO_LOG':'cargo::compiler::fingerprint=info'}))
    save()
for label,cwd in variants.items():
    source=cwd/'espanso/src/main.rs'
    stamp=source.stat()
    try:
        for i in range(3):
            os.utime(source,None)
            result['touch_main'][label].append(run(label,f'build-touch-main-{label}-{i}'))
            save()
    finally:
        os.utime(source,ns=(stamp.st_atime_ns,stamp.st_mtime_ns))
for relative in ['espanso-info/src/x11/native.h','espanso-clipboard/src/x11/native/clip/clip.h']:
    header=root/relative;stamp=header.stat()
    try:
        os.utime(header,None)
        row=run('audited','build-header-'+header.parent.name)
        row['header']=relative
        result['header_checks'].append(row)
        save()
    finally:
        os.utime(header,ns=(stamp.st_atime_ns,stamp.st_mtime_ns))
result['final_noop']=run('audited','build-final-noop')
result['final_binary_sha256']=hashlib.sha256((root/'target/audit/head/release/espanso').read_bytes()).hexdigest()
save()
print(json.dumps(result),flush=True)
