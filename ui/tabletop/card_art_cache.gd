class_name CardArtCache
extends Node

## ArkhamDB 英文卡图缓存与多格式解码器。
## 优先从 res://assets/cards/en/ 读取预拉取图源，其次从 user://card_cache/en/ 读取，
## 若本地缺失则异步通过 HTTPRequest 从 https://arkhamdb.com/bundles/cards/ 拉取并落盘缓存。
## 注意：ArkhamDB 的部分 .png URL 实际载荷为 JPEG，因此必须按文件魔数识别解码（禁止走 Godot .import）。

signal texture_loaded(cache_key: String, texture: ImageTexture)

const LOCAL_DIR: String = "res://assets/cards/en"
const USER_CACHE_DIR: String = "user://card_cache/en"
const ARKHAMDB_BASE: String = "https://arkhamdb.com/bundles/cards/"

var _textures: Dictionary = {}
var _inflight: Dictionary = {}


func _ready() -> void:
	DirAccess.make_dir_recursive_absolute(ProjectSettings.globalize_path(USER_CACHE_DIR))


static func key_for(definition_id: String, back_face: bool = false) -> String:
	if definition_id == "":
		return ""
	return "%sb" % definition_id if back_face else definition_id


func get_card_texture(definition_id: String, back_face: bool = false) -> ImageTexture:
	var key: String = key_for(definition_id, back_face)
	if key == "":
		return null
	if _textures.has(key):
		return _textures[key] as ImageTexture

	# 1. Local pre-fetched directory (res://assets/cards/en/)
	var local_path: String = "%s/%s.png" % [LOCAL_DIR, key]
	var tex: ImageTexture = _load_texture_from_disk(local_path)
	if tex != null:
		_textures[key] = tex
		return tex

	# 2. User cache directory (user://card_cache/en/)
	var user_path: String = "%s/%s.png" % [USER_CACHE_DIR, key]
	tex = _load_texture_from_disk(user_path)
	if tex != null:
		_textures[key] = tex
		return tex

	# 3. Fallback: if back_face was requested for a single-sided card, return front face
	if back_face and not TabletopCatalog.is_double_sided(definition_id):
		return get_card_texture(definition_id, false)

	# 4. Async HTTP fetch from ArkhamDB (non-blocking)
	_request_remote(key)
	return null


func _load_texture_from_disk(path: String) -> ImageTexture:
	if not FileAccess.file_exists(path):
		return null
	var bytes: PackedByteArray = FileAccess.get_file_as_bytes(path)
	if bytes.size() < 16:
		return null
	return _decode_image_bytes(bytes)


func _decode_image_bytes(bytes: PackedByteArray) -> ImageTexture:
	var img: Image = Image.new()
	var err: Error = ERR_FILE_CORRUPT
	# Detect magic bytes: PNG (89 50 4E 47), JPEG (FF D8 FF), WebP (52 49 46 46)
	if bytes.size() >= 4 and bytes[0] == 0x89 and bytes[1] == 0x50 and bytes[2] == 0x4E and bytes[3] == 0x47:
		err = img.load_png_from_buffer(bytes)
	elif bytes.size() >= 3 and bytes[0] == 0xFF and bytes[1] == 0xD8 and bytes[2] == 0xFF:
		err = img.load_jpg_from_buffer(bytes)
	elif bytes.size() >= 4 and bytes[0] == 0x52 and bytes[1] == 0x49 and bytes[2] == 0x46 and bytes[3] == 0x46:
		err = img.load_webp_from_buffer(bytes)
	else:
		err = img.load_png_from_buffer(bytes)
		if err != OK:
			err = img.load_jpg_from_buffer(bytes)
	if err != OK or img.is_empty():
		return null
	if img.get_format() != Image.FORMAT_RGBA8:
		img.convert(Image.FORMAT_RGBA8)
	img.generate_mipmaps()
	return ImageTexture.create_from_image(img)


func _request_remote(key: String) -> void:
	if _inflight.has(key) or not is_inside_tree():
		return
	_inflight[key] = true
	var req: HTTPRequest = HTTPRequest.new()
	req.timeout = 15.0
	add_child(req)
	var url: String = "%s%s.png" % [ARKHAMDB_BASE, key]
	req.request_completed.connect(_on_remote_completed.bind(key, req))
	var err: Error = req.request(url)
	if err != OK:
		_inflight.erase(key)
		req.queue_free()


func _on_remote_completed(
	result: int,
	response_code: int,
	_headers: PackedStringArray,
	body: PackedByteArray,
	key: String,
	req: HTTPRequest
) -> void:
	_inflight.erase(key)
	req.queue_free()
	if result != HTTPRequest.RESULT_SUCCESS or response_code != 200 or body.size() < 256:
		return
	var tex: ImageTexture = _decode_image_bytes(body)
	if tex == null:
		return
	_textures[key] = tex
	var save_path: String = "%s/%s.png" % [USER_CACHE_DIR, key]
	var f: FileAccess = FileAccess.open(save_path, FileAccess.WRITE)
	if f != null:
		f.store_buffer(body)
		f.close()
	texture_loaded.emit(key, tex)
