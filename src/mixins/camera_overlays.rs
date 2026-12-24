fn camera_overlays(value: Vec<horizon_client::hud_layout::GuiDraw>) -> Vec<horizon_client::hud_layout::GuiDraw> {
    // secondary/HudMixin.preventHudRender: the camera overlays are part of the HUD.
    if mod_zoomify_port::hooks::hud_hidden() { Vec::new() } else { value }
}
