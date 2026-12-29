# Verify the exact files the controller accepted before running any installer.
import hashlib
import json
import os
import pathlib
import re
import subprocess
import sys

part = sys.argv[1]
assert part in ('windows', 'mac', 'android', 'extension')
batch = re.fullmatch(r'deploy-([a-f0-9]{32})-[wmae]+', os.environ['GITHUB_REF_NAME'])[1]
tag = f'input-{batch}-{part}'
def gh(*args):
    return subprocess.check_output(['gh', 'release', *args])

meta = json.loads(gh('view', tag, '--json', 'isDraft,targetCommitish'))
sha = os.environ['GITHUB_SHA']
if not meta['isDraft'] or meta['targetCommitish'] != sha:
    raise ValueError('Wrong draft revision')
gh('download', tag, '--dir', 'package')
path = pathlib.Path('package')
raw = (path/'ready.json').read_bytes()
if hashlib.sha256(raw).hexdigest() != os.environ['EXPECTED']:
    raise ValueError('Wrong manifest digest')
info = json.loads(raw)
if (info['commit'], info['platform'], info['key']) != (sha, part, os.environ['CONTENT_KEY']):
    raise ValueError('Wrong source')
if os.environ.get('REQUIRE_GUEST') == 'yes':
    trial = info.get('trial', {})
    if (trial.get('suite') != f'{part}-v1' or trial.get('sha') != sha
            or trial.get('status') != 'passed' or trial.get('files') != info['files']
            or trial.get('provider') != {'windows': 'hyperv', 'mac': 'tart'}[part]):
        raise ValueError('Missing isolated test evidence')
if sorted(p.name for p in path.iterdir()) != sorted(['ready.json', *info['files']]):
    raise ValueError('Unexpected files')
for name, digest in info['files'].items():
    if not re.fullmatch(r'[A-Za-z0-9_+.()-]+', name) or hashlib.sha256((path/name).read_bytes()).hexdigest() != digest:
        raise ValueError('Invalid local package')
(path/'ready.json').unlink()
if part == 'android' and set(info['android']) != set(['use', 'sign-in']):
    raise ValueError('Incomplete emulator evidence')
for name in ('hub', 'hub.exe', 'keychain-test', 'keychain-test.exe'):
    if (path/name).exists():
        pathlib.Path('tests').mkdir(exist_ok=True)
        (path/name).replace(pathlib.Path('tests')/name)
