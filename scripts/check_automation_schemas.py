#!/usr/bin/env python3
"""Validate automation schemas and fixtures locally; needs jsonschema and PyYAML."""
import argparse
import json
from pathlib import Path

import jsonschema
from referencing import Registry, Resource
import yaml


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--output', type=Path, required=True)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent
    automation_path = root / 'schemas/automation.schema.json'
    match_path = root / 'schemas/match.schema.json'
    automation = json.loads(automation_path.read_text())
    matches = dict(json.loads(match_path.read_text()), **{'$id': match_path.as_uri()})
    for schema in (automation, matches):
        jsonschema.Draft7Validator.check_schema(schema)
    registry = Registry().with_resource(automation_path.as_uri(), Resource.from_contents(automation))
    action_validator = jsonschema.Draft7Validator(automation, registry=registry)
    match_validator = jsonschema.Draft7Validator(matches, registry=registry)
    action_validator.validate(yaml.safe_load((root / 'docs/wayland/examples/workflow.yml').read_text()))
    match_validator.validate(yaml.safe_load((root / 'docs/wayland/examples/matches.yml').read_text()))
    passed = 2
    for value in [
        {'actions': []},
        {'actions': [{'type': 'key', 'key': 'F01'}]},
        {'actions': [{'type': 'shortcut', 'keys': ['Ctrl', 'A', 'Bogus']}]},
        {'actions': [{'type': 'repeat', 'count': 21, 'actions': [{'type': 'key', 'key': 'Tab'}]}]},
    ]:
        assert not action_validator.is_valid(value)
        passed += 1
    actions = [{'type': 'key', 'key': 'Tab'}]
    for value in [
        {'matches': [{'trigger': ':a', 'actions': actions, 'replace': 'bad'}]},
        {'matches': [{'regex': '.*', 'actions': actions}]},
        {'matches': [{'actions': actions}]},
    ]:
        assert not match_validator.is_valid(value)
        passed += 1
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps({'passed': passed, 'failed': 0,
                                     'scope': 'schema structure and fixtures; runtime enforces expanded budgets'}, indent=2) + '\n')
    print(f'{passed} schema checks passed')


if __name__ == '__main__':
    main()
