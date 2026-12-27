extends SceneTree

## Headless smoke test for Godot GDExtension RulesBridge + RulesBridgeClient + Gathering vertical slice.
## Run with: godot --headless --path . -s res://tests/test_tabletop_bridge.gd

func _initialize() -> void:
	print("=== RulesBridge Tabletop Smoke Test ===")
	var client: RulesBridgeClient = RulesBridgeClient.new()
	if not client.is_ready():
		push_error("RulesBridge not available: " + client.last_error())
		quit(1)
		return

	var loaded: int = client.load_canonical_ir()
	if loaded != 426:
		push_error("Expected 426 IR abilities, got %d (%s)" % [loaded, client.last_error()])
		quit(1)
		return

	var vs0: Dictionary = client.init_preset_scenario("the_gathering")
	if vs0.has("_error"):
		push_error("init_preset_scenario failed: " + str(vs0["_error"]))
		quit(1)
		return

	# 1. Campaign setup -> PickOption(standard) -> 16-token Standard bag
	var camp: Dictionary = client.trigger_flow("seq.campaign", {"step": "campaign_setup", "campaign_id": "night_of_the_zealot"}, "", "inv_roland", 10)
	if str(camp.get("status", "")) != "need_interaction":
		push_error("Expected campaign_setup need_interaction, got: " + JSON.stringify(camp))
		quit(1)
		return
	var pi1: Dictionary = camp["interaction"] as Dictionary
	var sub1: Dictionary = client.submit_interaction(str(pi1["interaction_id"]), {"kind": "picked_option", "option_id": "standard"})
	if str(sub1.get("status", "")) != "resolved":
		push_error("Expected campaign_setup resolved, got: " + JSON.stringify(sub1))
		quit(1)
		return

	# 2. Scenario setup -> Roland in Study
	var sc: Dictionary = client.trigger_flow("seq.setup", {"step": "scenario_setup", "scenario_id": "the_gathering"}, "", "inv_roland", 11)
	if str(sc.get("status", "")) != "done":
		push_error("Expected scenario_setup done, got: " + JSON.stringify(sc))
		quit(1)
		return

	# 3. Action Window -> Play Emergency Cache (+3 resources)
	var pw: Dictionary = client.open_action_window("inv_roland", 12)
	if str(pw.get("status", "")) != "need_interaction":
		push_error("Expected action PlayerWindow, got: " + JSON.stringify(pw))
		quit(1)
		return
	var pw_req: Dictionary = pw["interaction"] as Dictionary
	var sub2: Dictionary = client.submit_interaction(
		str(pw_req["interaction_id"]),
		{"kind": "player_window_choice", "entry_id": "play:c_ecache:01588:play:0"}
	)
	if str(sub2.get("status", "")) != "resolved":
		push_error("Expected Emergency Cache resolved, got: " + JSON.stringify(sub2))
		quit(1)
		return

	var vs: Dictionary = client.fetch_view_state()
	var chaos: Dictionary = vs.get("chaos_bag", {}) as Dictionary
	var invs: Array = vs.get("investigators", []) as Array
	var roland: Dictionary = invs[0] as Dictionary
	if int(chaos.get("pool_count", 0)) != 16 or int(roland.get("resources", 0)) != 8 or str(roland.get("location_id", "")) != "loc_study":
		push_error("Unexpected final ViewState: " + JSON.stringify(vs))
		quit(1)
		return

	print("PASS: RulesBridge loaded 426 IR abilities and drove Gathering via 5-kind PI contract!")
	quit(0)
