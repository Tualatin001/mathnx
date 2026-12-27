#!/usr/bin/env python3
"""Canonical YAML drift + schema check for the Rust + Dioxus edition.

YAML in lattice-rs/config and lattice-rs/data is the canonical content source.
This script:
  1. Validates schema/version headers on every canonical YAML asset.
  2. Validates cross-references, topic counts, inline checks and scope coverage.
  3. Compares shared content sets with the legacy zero-build JS app so either
     side drifting is caught early.
  4. Verifies every JS procedural family is either mapped to a YAML template or
     explicitly listed in data/tasks/scope.yaml as scoped out.

Run: python3 lattice-rs/scripts/check_drift.py
Requires: PyYAML + node (to evaluate legacy JS data modules).
"""
import json
import pathlib
import subprocess
import sys
import tempfile

import yaml

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent
REPO = ROOT.parent

SCHEMAS = {
    'config/app.yaml': 'lattice.config.app',
    'data/config/topics.yaml': 'lattice.topics',
    'data/tasks/curated.yaml': 'lattice.tasks.curated',
    'data/tasks/templates.yaml': 'lattice.tasks.templates',
    'data/tasks/trainer_sets.yaml': 'lattice.tasks.trainer_sets',
    'data/tasks/scope.yaml': 'lattice.content.scope',
    'data/courses/calculus_units.yaml': 'lattice.courses.calculus',
    'data/courses/deep_lessons.yaml': 'lattice.courses.deep_lessons',
    'data/exams.yaml': 'lattice.exams',
    'data/labs.yaml': 'lattice.labs',
    'data/lab_lessons.yaml': 'lattice.lab_lessons',
    'data/marathons.yaml': 'lattice.marathons',
    'data/paths.yaml': 'lattice.paths',
    'data/playbooks.yaml': 'lattice.playbooks',
    'data/presets.yaml': 'lattice.presets',
    'data/trainers.yaml': 'lattice.trainers',
    'data/animations.yaml': 'lattice.animations',
    'data/saves/default.yaml': 'lattice.save',
}
CURRENT_VERSION = 1

errors = []
warnings = []


def fail(msg):
    errors.append(msg)


def load(rel):
    path = ROOT / rel
    if not path.is_file():
        fail(f'missing canonical YAML: lattice-rs/{rel}')
        return None
    try:
        return yaml.safe_load(path.read_text())
    except Exception as exc:  # noqa: BLE001
        fail(f'{rel}: invalid YAML: {exc}')
        return None


def check_headers():
    for rel, expected in SCHEMAS.items():
        path = ROOT / rel
        if not path.is_file():
            fail(f'missing canonical YAML: lattice-rs/{rel}')
            continue
        try:
            doc = yaml.safe_load(path.read_text())
        except Exception as exc:  # noqa: BLE001
            fail(f'{rel}: invalid YAML: {exc}')
            continue
        if not isinstance(doc, dict):
            fail(f'{rel}: top-level value must be a mapping')
            continue
        if doc.get('schema') != expected:
            fail(f"{rel}: schema is {doc.get('schema')!r}, expected {expected!r}")
        if doc.get('version') != CURRENT_VERSION:
            fail(f"{rel}: version is {doc.get('version')!r}, expected {CURRENT_VERSION}")


def check_support_yaml():
    """Parse every API example, schema and OpenAPI document as YAML."""
    files = sorted(list((ROOT / 'api').rglob('*.yaml')) + list((ROOT / 'schemas').rglob('*.yaml')))
    if not files:
        fail('no API/schema YAML files found')
        return 0
    for path in files:
        rel = path.relative_to(ROOT)
        try:
            doc = yaml.safe_load(path.read_text())
        except Exception as exc:  # noqa: BLE001
            fail(f'{rel}: invalid YAML: {exc}')
            continue
        if not isinstance(doc, dict) or not doc:
            fail(f'{rel}: expected a non-empty YAML mapping')
    return len(files)


def dump_js():
    tmp = tempfile.NamedTemporaryFile(prefix='lattice-drift-', suffix='.json', delete=False)
    tmp.close()
    try:
        subprocess.run(['node', str(HERE / 'dump_js.mjs'), tmp.name], check=True, stdout=subprocess.DEVNULL)
        return json.loads(pathlib.Path(tmp.name).read_text())
    finally:
        pathlib.Path(tmp.name).unlink(missing_ok=True)


def check_canonical():
    templates = (load('data/tasks/templates.yaml') or {}).get('templates', [])
    curated = (load('data/tasks/curated.yaml') or {}).get('tasks', [])
    topics = load('data/config/topics.yaml') or {}
    deep = load('data/courses/deep_lessons.yaml') or {}
    units = load('data/courses/calculus_units.yaml') or {}
    scope = load('data/tasks/scope.yaml') or {}
    trainers = load('data/trainers.yaml') or {}
    labs = load('data/labs.yaml') or {}
    exams = load('data/exams.yaml') or {}
    paths = load('data/paths.yaml') or {}
    presets = load('data/presets.yaml') or {}
    animations = load('data/animations.yaml') or {}
    playbooks = load('data/playbooks.yaml') or {}
    marathons = load('data/marathons.yaml') or {}
    lessons = [l for g in deep.get('groups', []) for l in g.get('lessons', [])]

    template_ids = [t['id'] for t in templates]
    if len(template_ids) != len(set(template_ids)):
        fail('templates.yaml: duplicate template ids')
    curated_ids = [t['id'] for t in curated]
    if len(curated_ids) != len(set(curated_ids)):
        fail('curated.yaml: duplicate task ids')

    # Topic registry counts must match canonical YAML (procedural templates + curated gems).
    topic_ids = [t['id'] for t in topics.get('topics', [])]
    by_topic = {}
    for t in templates:
        by_topic[t['topic']] = by_topic.get(t['topic'], 0) + 1
    cur_by_topic = {}
    for t in curated:
        cur_by_topic[t['topic']] = cur_by_topic.get(t['topic'], 0) + 1
    non_mental = sum(n for k, n in by_topic.items() if k != 'mental')
    expected_counts = {
        'procedural': non_mental,
        'curated': len(curated),
        'all': non_mental + len(curated),
    }
    for key, value in expected_counts.items():
        actual = (topics.get('counts') or {}).get(key)
        if actual != value:
            fail(f'topics.yaml: counts.{key} is {actual}, expected {value}')
    for entry in topics.get('topics', []):
        tid = entry['id']
        if tid == 'mixed':
            expected = non_mental + len(curated)
        elif tid == 'curated':
            expected = len(curated)
        else:
            expected = by_topic.get(tid, 0) + cur_by_topic.get(tid, 0)
        if entry.get('count') != expected:
            fail(f"topics.yaml: topic '{tid}' count is {entry.get('count')}, expected {expected}")
        if tid not in ('mixed', 'curated') and tid not in by_topic and tid not in cur_by_topic:
            fail(f"topics.yaml: unknown topic '{tid}'")

    # Inline checks map to real templates and cover every deep lesson.
    inline = deep.get('inline_checks') or {}
    for lesson in lessons:
        ids = inline.get(lesson['id'], [])
        if len(ids) != 2:
            fail(f"deep_lessons.yaml: lesson '{lesson['id']}' has {len(ids)} inline checks (expected 2)")
        for tid in ids:
            if tid not in template_ids:
                fail(f"deep_lessons.yaml: lesson '{lesson['id']}' inline check '{tid}' is not a template")
    for lid in inline:
        if lid not in {l['id'] for l in lessons}:
            fail(f"deep_lessons.yaml: inline_checks references unknown lesson '{lid}'")

    # Deep-dive references from calculus units.
    for unit in units.get('units', []):
        for lid in (unit.get('lesson') or {}).get('deep_dive_lessons', []):
            if lid not in {l['id'] for l in lessons}:
                fail(f"calculus_units.yaml: unit '{unit['id']}' references unknown lesson '{lid}'")

    # Basic integrity checks for exam/lab/path/playbook datasets.
    exam_ids = [e['id'] for e in exams.get('exams', [])]
    if len(exam_ids) != len(set(exam_ids)):
        fail('exams.yaml: duplicate exam ids')
    for exam in exams.get('exams', []):
        if not exam.get('questions'):
            fail(f"exams.yaml: exam '{exam['id']}' has no questions")
        qids = [q['id'] for q in exam['questions']]
        if len(qids) != len(set(qids)):
            fail(f"exams.yaml: duplicate question id in '{exam['id']}'")

    lab_ids = [l['id'] for l in labs.get('labs', [])]
    if len(lab_ids) != len(set(lab_ids)):
        fail('labs.yaml: duplicate lab ids')
    for lab in labs.get('labs', []):
        tids = [t['id'] for c in lab.get('categories', []) for t in c.get('tasks', [])]
        if len(tids) != len(set(tids)):
            fail(f"labs.yaml: duplicate task id in '{lab['id']}'")

    for p in paths.get('paths', []):
        for step in p.get('steps', []):
            if not step.get('href'):
                fail(f"paths.yaml: path '{p['id']}' step '{step.get('id')}' has no href")
    pb_modes = set((playbooks.get('playbooks') or {}).keys())
    expected_modes = {m['id'] for m in marathons.get('modes', [])}
    if pb_modes != expected_modes:
        fail(f"playbooks.yaml: modes {sorted(pb_modes)} do not match marathons.yaml modes {sorted(expected_modes)}")

    # Scope manifest integrity.
    ported = scope.get('ported_templates') or []
    scoped = scope.get('scoped_out') or {}
    for entry in ported:
        if entry.get('template') not in template_ids:
            fail(f"scope.yaml: ported template '{entry.get('template')}' not found in templates.yaml")
    if scoped.get('interactive_trainers') and set(scoped['interactive_trainers']) - {t['mode'] for t in trainers.get('trainers', [])}:
        fail('scope.yaml: scoped_out.interactive_trainers references unknown trainer modes')
    return {
        'templates': templates,
        'curated': curated,
        'lessons': lessons,
        'deep': deep,
        'paths': paths,
        'presets': presets,
        'animations': animations,
        'trainers': trainers,
        'labs': labs,
        'scope': scope,
        'marathons': marathons,
    }



def check_legacy_drift(canon):
    data = dump_js()

    def compare_ids(label, yaml_items, js_items, yaml_key='id', js_key='id'):
        y_ids = [x[yaml_key] for x in yaml_items]
        j_ids = [x[js_key] for x in js_items]
        if set(y_ids) != set(j_ids):
            fail(f'drift in {label}: YAML-only={sorted(set(y_ids) - set(j_ids))} JS-only={sorted(set(j_ids) - set(y_ids))}')
        if len(y_ids) != len(j_ids):
            fail(f'drift in {label}: count YAML={len(y_ids)} JS={len(j_ids)}')

    compare_ids('curated tasks', canon['curated'], data['curated'])
    js_curated = {t['id']: t for t in data['curated']}
    for t in canon['curated']:
        jt = js_curated.get(t['id'])
        if jt and jt.get('prompt') != t.get('prompt'):
            fail(f"drift in curated prompt for '{t['id']}'")
    js_lessons = [l for g in data['deep_groups'] for l in g['lessons']]
    compare_ids('deep lessons', canon['lessons'], js_lessons)
    compare_ids('paths', canon['paths'].get('paths', []), data['paths'])
    compare_ids('presets', canon['presets'].get('presets', []), data['presets'])
    compare_ids('animations', canon['animations'].get('animations', []), data['animations'])
    compare_ids('trainers', canon['trainers'].get('trainers', []), data['tracks'], yaml_key='mode', js_key='mode')
    compare_ids('labs', canon['labs'].get('labs', []), data['labs_meta'])

    # Lab drill counts: YAML must match the legacy JS task packs (6 labs + LA lab).
    js_counts = {l['id']: sum(len(c.get('tasks', [])) for c in l.get('categories', [])) for l in data['tui_labs'].get('labs', [])}
    js_counts['linearalgebra'] = sum(len(v) for v in data['la_tasks'].values())
    for lab in canon['labs'].get('labs', []):
        actual = sum(len(c.get('tasks', [])) for c in lab.get('categories', []))
        expected = js_counts.get(lab['id'])
        if expected is not None and actual != expected:
            fail(f"drift in lab '{lab['id']}' task count: YAML={actual} JS={expected}")

    # Scope partition: every legacy procedural family is mapped or explicitly scoped out.
    scope = canon['scope']
    template_ids = {t['id'] for t in canon['templates']}
    js_proc = set(data['procedural_ids'])
    mapped_js = set()
    for entry in scope.get('ported_templates') or []:
        tid = entry.get('template')
        if tid not in template_ids:
            fail(f"scope.yaml: unknown template '{tid}'")
        for jid in entry.get('covers_js') or []:
            if jid not in js_proc:
                fail(f"scope.yaml: covers_js '{jid}' is not a legacy procedural family")
            mapped_js.add(jid)
    scoped_out = set((scope.get('scoped_out') or {}).get('js_generator_families') or [])
    unknown = scoped_out - js_proc
    if unknown:
        fail(f'scope.yaml: scoped_out lists unknown JS families: {sorted(unknown)}')
    overlap = mapped_js & scoped_out
    if overlap:
        fail(f'scope.yaml: families both mapped and scoped out: {sorted(overlap)}')
    uncovered = js_proc - mapped_js - scoped_out
    if uncovered:
        fail(f'scope.yaml: JS families neither mapped nor scoped out: {sorted(uncovered)}')
    yaml_only = set((scope.get('scoped_out') or {}).get('yaml_only_templates') or [])
    expected_yaml_only = template_ids - {e['template'] for e in scope.get('ported_templates') or []}
    if yaml_only != expected_yaml_only:
        fail(f'scope.yaml: yaml_only_templates mismatch: listed={sorted(yaml_only)} expected={sorted(expected_yaml_only)}')
    return {
        'js_procedural_families': len(js_proc),
        'mapped_families': len(mapped_js),
        'scoped_out_families': len(scoped_out),
    }


def main():
    check_headers()
    support_yaml = check_support_yaml()
    canon = check_canonical() if not any('missing canonical YAML' in e for e in errors) else None
    summary = {}
    if canon is not None:
        summary = check_legacy_drift(canon)
    if errors:
        print(f'DRIFT CHECK FAILED ({len(errors)} problem(s)):')
        for e in errors:
            print('  -', e)
        return 1
    for w in warnings:
        print('warning:', w)
    print('DRIFT CHECK OK')
    print(f"  canonical YAML assets checked: {len(SCHEMAS)}")
    print(f"  API/schema YAML documents checked: {support_yaml}")
    print(f"  templates: {len(canon['templates'])} · curated: {len(canon['curated'])} · deep lessons: {len(canon['lessons'])}")
    print(f"  JS procedural families: {summary.get('js_procedural_families')} · mapped: {summary.get('mapped_families')} · explicitly scoped out: {summary.get('scoped_out_families')}")
    print(f"  labs: {len(canon['labs'].get('labs', []))} · exams: {len((load('data/exams.yaml') or {}).get('exams', []))}")
    return 0


if __name__ == '__main__':
    sys.exit(main())
