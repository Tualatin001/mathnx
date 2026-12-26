#!/usr/bin/env python3
"""Convert existing Lattice data assets (JS/JSON) into YAML for lattice-rs.
Source of truth stays the main project data; this script is reproducible:
    python3 scripts/convert.py
Requires: node (to evaluate JS data modules) and PyYAML.
"""
import json, re, subprocess, html, pathlib, sys
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent
sys.path.insert(0, str(HERE))
import yaml

def run_node_dump():
    tmp = ROOT / 'scripts' / '_dump.json'
    subprocess.run(['node', str(HERE / 'dump_js.mjs'), str(tmp)], check=True)
    data = json.loads(tmp.read_text())
    tmp.unlink()
    return data

def snake(k):
    if k in ('type',): return k
    k = re.sub(r'([a-z0-9])([A-Z])', r'\1_\2', k)
    k = re.sub(r'([A-Z]+)([A-Z][a-z])', r'\1_\2', k)
    return k.lower()

def snake_keys(obj, drop=('_dir', 'generated_from')):
    if isinstance(obj, dict):
        out = {}
        for k, v in obj.items():
            if k in drop: continue
            out[snake(k)] = snake_keys(v)
        return out
    if isinstance(obj, list):
        return [snake_keys(x) for x in obj]
    return obj

def clean_html(s):
    if not isinstance(s, str): return s
    s = s.replace('<br>', '\n').replace('<br/>', '\n').replace('</p>', '\n')
    s = re.sub(r'<[^>]+>', '', s)
    s = html.unescape(s)
    s = re.sub(r'[ \t]+\n', '\n', s)
    s = re.sub(r'\n{3,}', '\n\n', s)
    return s.strip()

INLINE_MAP = {
    'calc-limits': ['calc-lim-factor', 'calc-lim-trig'],
    'calc-derivatives': ['calc-deriv-power', 'calc-deriv-product'],
    'calc-rules': ['calc-deriv-chain', 'calc-deriv-quotient'],
    'calc-applications': ['calc-app-optimize', 'calc-app-related'],
    'calc-curve-analysis': ['calc-app-tangent', 'calc-deriv-power'],
    'calc-integrals': ['calc-int-poly', 'calc-int-area'],
    'calc-ftc': ['calc-int-poly', 'calc-int-area'],
    'calc-techniques': ['calc-int-sub', 'calc-int-avg'],
    'calc-integration-apps': ['calc-int-area', 'calc-int-avg'],
    'calc-series': ['calc-series-geom', 'calc-series-radius'],
    'calc-diffeq': ['calc-ode-growth', 'calc-ode-separable'],
    'calc-capstone': ['calc-app-optimize', 'calc-ode-separable'],
    'nt-modular': ['nt-modpow', 'nt-modinv'],
    'complex-euler': ['cx-mult-real', 'cx-mod-triple'],
    'la-eigen': ['la-eigen-sum', 'la-det2'],
    'quaternion-rotation': ['quat-rotation-angle', 'quat-norm'],
    'geometry-pythagoras': ['geo-distance', 'geo-triangle-area'],
    'graphs-euler': ['graph-euler-faces', 'graph-tree-edges'],
}

def map_inline_checks(raw):
    return {lesson: INLINE_MAP.get(lesson, arr) for lesson, arr in raw.items()}

def write_yaml(rel, obj, header=None):
    p = ROOT / rel
    p.parent.mkdir(parents=True, exist_ok=True)
    text = yaml.safe_dump(obj, sort_keys=False, allow_unicode=True, width=120)
    if header:
        text = f"# {header}\n" + text
    p.write_text(text)
    print(f"wrote {rel} ({len(text)//1024} KB)")

def main():
    d = run_node_dump()
    write_yaml('data/config/topics.yaml', snake_keys({
        'counts': d['counts'],
        'topics': d['topics'],
    }), 'Topic registry — mirrors the web app topics + generator counts.')

    # Curated tasks
    curated = []
    for t in d['curated']:
        task = snake_keys(t)
        # drop empty optional fields for clean YAML
        for key in ['mistakes', 'options', 'concept']:
            if key in task and not task[key]: task.pop(key)
        if task.get('unit') is None: task.pop('unit', None)
        if not task.get('meta'): task.pop('meta', None)
        curated.append(task)
    write_yaml('data/tasks/curated.yaml', {'version': 1, 'tasks': curated}, 'Curated "interesting problems" task set (36 gems).')

    # Calculus units + final
    write_yaml('data/courses/calculus_units.yaml', snake_keys({
        'version': 1,
        'units': d['calculus']['units'],
        'final': d['calculus']['final'],
    }), 'Seven-unit calculus course: tight unit sheets, animations, deep-dive links.')

    # Deep lessons (12 calculus + 6 beyond-calculus)
    write_yaml('data/courses/deep_lessons.yaml', snake_keys({
        'version': 1,
        'groups': d['deep_groups'],
        'inline_checks': map_inline_checks(d['inline_checks']),
    }), '18 full lessons in two groups + inline-check generator mapping.')

    write_yaml('data/paths.yaml', {'version': 1, 'paths': snake_keys(d['paths'])}, 'Guided learning paths — steps reference existing experiences.')

    presets = []
    for pr in d['presets']:
        pr = snake_keys(pr)
        for it in pr.get('items', []):
            it.pop('snake', None)
        presets.append(pr)
    write_yaml('data/presets.yaml', {'version': 1, 'presets': presets}, 'Graph Studio / Library presets.')

    write_yaml('data/trainers.yaml', {'version': 1, 'trainers': snake_keys(d['tracks'])}, 'Six visual training grounds.')

    write_yaml('data/animations.yaml', {'version': 1, 'animations': snake_keys(d['animations'])}, 'Animated explanation registry (14).')

    write_yaml('data/playbooks.yaml', {'version': 1, 'playbooks': snake_keys(d['playbooks'])}, 'Blitz playbook pages per mode.')

    write_yaml('data/exams.yaml', snake_keys(d['exams']), 'Exam Hall — 7 papers / 56 questions with hints, solutions, suggestions, formula sheets.')

    # Labs: merge 6 labs from extensions/out + linear algebra lab
    labs = []
    for lab in d['tui_labs'].get('labs', []):
        lab = snake_keys(lab)
        for c in lab.get('categories', []):
            for t in c.get('tasks', []):
                for k in ('prompt', 'hint', 'solution', 'explain'):
                    if k in t: t[k] = clean_html(t[k])
                if 'fields' in t:
                    t['fields'] = [f.get('label', '') if isinstance(f, dict) else f for f in t['fields']]
        for k in ('blurb', 'tagline'):
            if k in lab: lab[k] = clean_html(lab[k])
        labs.append(lab)

    meta = {m['id']: m for m in d['labs_meta']}
    la_meta = meta['linearalgebra']
    la_cats = []
    cat_titles = {'determinants': 'Determinants', 'eigen': 'Eigenvectors & eigenvalues', 'systems': 'Systems & inverses'}
    for key, tasks in d['la_tasks'].items():
        clean_tasks = []
        for idx, t in enumerate(tasks):
            t2 = snake_keys(t)
            t2.setdefault('id', f'la-{key}-{idx + 1}')
            for k in ('prompt', 'hint', 'solution', 'explain'):
                if k in t2: t2[k] = clean_html(t2[k])
            t2['type'] = t.get('type', 'numeric')
            t2['fields'] = [f.get('label', '') if isinstance(f, dict) else f for f in t.get('fields', [])]
            if t.get('visual') is not None: t2['visual'] = t['visual']
            clean_tasks.append(t2)
        la_cats.append({'id': key, 'title': cat_titles.get(key, key.title()), 'tasks': clean_tasks})
    la_lab = {
        'id': 'linearalgebra',
        'title': la_meta['title'],
        'short': la_meta.get('short', 'Linear algebra'),
        'eyebrow': la_meta.get('eyebrow', 'LINEAR ALGEBRA LAB'),
        'tagline': la_meta.get('tagline', ''),
        'blurb': la_meta.get('blurb', ''),
        'color': la_meta.get('color', '#FF6B4A'),
        'formulas': [
            'det [[a,b],[c,d]] = ad − bc   ·   trace = a + d',
            'Characteristic equation: λ² − tr·λ + det = 0',
            'Eigenvector: A v = λ v   ·   eigenvalues of A: λ₁λ₂ = det, λ₁+λ₂ = tr',
            'Inverse (det ≠ 0): A⁻¹ = 1/det · [[d, −b], [−c, a]]',
        ],
        'facts': [
            {'title': 'Determinant = area scale', 'body': '|det A| scales area; the sign tracks orientation (reflection flips it).'},
            {'title': 'Eigen-directions', 'body': 'Eigenvectors are directions that survive a linear map unchanged except for a stretch λ.'},
            {'title': 'Trace–determinant', 'body': 'The eigenvalues solve λ² − tr(A)λ + det(A) = 0 — no matrix needed.'},
        ],
        'categories': la_cats,
    }
    labs.append(la_lab)
    # put labs in app order
    order = ['trig', 'complex', 'quaternion', 'geometry', 'graphs', 'numbertheory', 'linearalgebra']
    labs.sort(key=lambda l: order.index(l['id']) if l['id'] in order else 99)
    write_yaml('data/labs.yaml', {'version': 1, 'labs': labs}, 'Seven interactive labs — formulas, facts, drill banks (161 tasks).')

    # Lab mini-lessons
    write_yaml('data/lab_lessons.yaml', {'version': 1, 'lessons': snake_keys(d['lab_lessons'])}, 'Collapsible mini-lessons for labs.')

    print('summary:',
          'curated', len(curated),
          'units', len(d['calculus']['units']),
          'deep groups', len(d['deep_groups']),
          'paths', len(d['paths']),
          'presets', len(presets),
          'labs', len(labs), 'lab tasks', sum(len(c['tasks']) for l in labs for c in l['categories']),
          'exams', len(d['exams']['exams']))

if __name__ == '__main__':
    main()
