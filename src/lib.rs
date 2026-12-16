use horizon_mod_sdk::{
    game,
    render::{self, ItemShape, Point, Rect, Shape, TextShape},
    storage, Mod, Registration,
};

const W: f32 = 56.0;
const H: f32 = 72.0;
const ROW: f32 = 18.0;

// cabeça, peitoral, calça, bota
const ORDER: [u32; 4] = [39, 38, 37, 36];

struct Row {
    item: String,
    left: u32,
    max_damage: u32,
}

struct ArmorHud {
    x: f32,
    y: f32,
    rows: Vec<Row>,
}

fn load_pos() -> (f32, f32) {
    if let Some(bytes) = storage::get("pos") {
        if let Ok(s) = String::from_utf8(bytes) {
            let mut it = s.split(',');
            if let (Some(a), Some(b)) = (it.next(), it.next()) {
                if let (Ok(a), Ok(b)) = (a.parse::<f32>(), b.parse::<f32>()) {
                    return (a, b);
                }
            }
        }
    }
    (4.0, 4.0)
}

impl ArmorHud {
    fn save(&self) {
        let text = format!("{},{}", self.x, self.y);
        let _ = storage::set("pos", text.as_bytes());
    }

    fn draw(&self) {
        let mut shapes = Vec::new();
        for (i, r) in self.rows.iter().enumerate() {
            let y = self.y + i as f32 * ROW;
            shapes.push(Shape::Item(ItemShape {
                item: r.item.clone(),
                at: Point { x: self.x, y },
                scale: 1.0,
            }));
            if r.max_damage > 0 {
                let frac = r.left as f32 / r.max_damage as f32;
                let color = if frac > 0.5 {
                    0x55FF55
                } else if frac > 0.2 {
                    0xFFFF55
                } else {
                    0xFF5555
                };
                shapes.push(Shape::Text(TextShape {
                    text: r.left.to_string(),
                    at: Point { x: self.x + 20.0, y: y + 4.0 },
                    color,
                    centered: false,
                    shadow: true,
                }));
            }
        }
        render::set_hud(&shapes);
        if shapes.is_empty() {
            render::set_hud_drag(None);
        } else {
            render::set_hud_drag(Some(Rect {
                x: self.x,
                y: self.y,
                w: W,
                h: self.rows.len() as f32 * ROW,
            }));
        }
    }
}

impl Mod for ArmorHud {
    fn init() -> Result<(Self, Registration), String> {
        let (x, y) = load_pos();
        Ok((
            ArmorHud { x, y, rows: Vec::new() },
            Registration::new().on_tick().on_frame(),
        ))
    }

    fn tick(&mut self, tick: u64) {
        if tick % 10 != 0 {
            return;
        }
        let stacks = game::stacks();
        self.rows.clear();
        for slot in ORDER {
            if let Some(s) = stacks.iter().find(|s| s.slot == slot) {
                self.rows.push(Row {
                    item: s.id.clone(),
                    left: s.max_damage.saturating_sub(s.damage),
                    max_damage: s.max_damage,
                });
            }
        }
        self.draw();
    }

    fn frame(&mut self, _seconds: f32) {
        if let Some(d) = render::take_hud_drag() {
            let (gw, gh) = render::gui_size();
            self.x = (self.x + d.dx).clamp(0.0, (gw - W).max(0.0));
            self.y = (self.y + d.dy).clamp(0.0, (gh - H).max(0.0));
            self.draw();
            if d.done {
                self.save();
            }
        }
    }
}

horizon_mod_sdk::export_mod!(ArmorHud);
