# The stages

One file per stage: its questions, the documents it writes and its gate. groundwork reads them at
run time, so changing a question never needs a rebuild. Your own catalog folder can override any of
them (`groundwork doctor` shows where it is).

## A question

| Field | Meaning |
|---|---|
| `id` | the answer's key in `groundwork.yaml` |
| `type` | `select`, `multiselect`, `text`, `number`, `confirm`, `list` (one line per item, empty to finish) or `group` (a set of fields) |
| `message` | what's asked |
| `help` | a line under the question |
| `options` | for `select` and `multiselect`: `value` and `label` |
| `options_from` | options built from earlier answers or the catalog: `use_cases`, `stories`, `stacks:<part>`, `hosts` |
| `recommended` | the option preselected |
| `default` | the text preselected; `default_from: { answer: <stage>.<id>, filter: slug }` builds it from an earlier answer |
| `required` | `false` lets it be left empty |
| `max_length` | for `text` |
| `repeat` | for `group`: ask "add another?" after each one |
| `fields` | for `group`: its questions |
| `when` | `{ answer: <stage>.<id>, equals: x }`, `in: [..]`, `contains: x` or `not_equals: x`: ask only then |

## Outputs

Each output renders a template from `catalog/docs/` to a path. `each: <list>` renders it once per
item, with the item as `item`: it's a dotted path into the context, such as `features`, `decisions` or
`mvp_pages.pages`. Paths and templates use the same variables.
