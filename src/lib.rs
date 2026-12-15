use horizon_mod_sdk::{
    game,
    render::{self, Corner, ItemShape, Point, Shape, TextShape},
    Mod, Registration,
};

struct ArmorHud;

// cabeça, peitoral, calça, bota
const ORDER: [u32; 4] = [39, 38, 37, 36];

impl Mod for ArmorHud {
    fn init() -> Result<(Self, Registration), String> {
        Ok((ArmorHud, Registration::new().on_tick()))
    }

    fn tick(&mut self, tick: u64) {
        if tick % 10 != 0 {
            return;
        }
        let stacks = game::stacks();
        let mut shapes = Vec::new();
        let mut y = 0.0f32;

        for slot in ORDER {
            let Some(s) = stacks.iter().find(|s| s.slot == slot) else {
                continue;
            };
            shapes.push(Shape::Item(ItemShape {
                item: s.id.clone(),
                at: Point { x: 0.0, y },
                scale: 1.0,
            }));
            if s.max_damage > 0 {
                let left = s.max_damage.saturating_sub(s.damage);
                let frac = left as f32 / s.max_damage as f32;
                let color = if frac > 0.5 {
                    0x55FF55
                } else if frac > 0.2 {
                    0xFFFF55
                } else {
                    0xFF5555
                };
                shapes.push(Shape::Text(TextShape {
                    text: left.to_string(),
                    at: Point { x: 20.0, y: y + 4.0 },
                    color,
                    centered: false,
                    shadow: true,
                }));
            }
            y += 18.0;
        }

        if shapes.is_empty() {
            render::clear_corner();
        } else {
            render::set_corner(Corner::TopLeft, 56.0, y, &shapes);
        }
    }
}

horizon_mod_sdk::export_mod!(ArmorHud);
