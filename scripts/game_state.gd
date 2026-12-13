extends Node

## Переходы между меню, уровнем и редактором. Сцена уровня читает
## `pending_level_file`, чтобы открыть выбранный JSON, а редактор хранит
## `editor_level_file` между сценами.

var pending_level_file := ""
var editor_level_file := ""


func consume_pending_level_file() -> String:
	var value := pending_level_file
	pending_level_file = ""
	return value


func reset() -> void:
	pending_level_file = ""
	editor_level_file = ""
