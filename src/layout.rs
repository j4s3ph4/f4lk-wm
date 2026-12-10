#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layout {
    MasterStack,
    Monocle,
    Columns,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placement {
    pub window: usize,
    pub rect: Rect,
}

pub fn arrange(windows: &[usize], screen: Rect, layout: Layout, gap: i32) -> Vec<Placement> {
    if windows.is_empty() || screen.width <= 0 || screen.height <= 0 {
        return Vec::new();
    }

    let gap = gap.max(0);
    let count = windows.len();
    let mut result = Vec::with_capacity(count);

    match layout {
        Layout::Monocle => {
            for &window in windows {
                result.push(Placement {
                    window,
                    rect: screen,
                });
            }
        }
        Layout::MasterStack if count > 1 => {
            let master_width = ((screen.width as f32) * 0.60) as i32;
            let stack_width = screen.width - master_width;
            let master = Rect {
                x: screen.x,
                y: screen.y,
                width: (master_width - gap).max(1),
                height: screen.height,
            };

            result.push(Placement {
                window: windows[0],
                rect: master,
            });

            let stack_count = count - 1;
            let available = screen.height - gap * (stack_count as i32 - 1);
            let base_height = (available / stack_count as i32).max(1);

            for (index, &window) in windows[1..].iter().enumerate() {
                let y_offset = index as i32 * (base_height + gap);
                let height = if index == stack_count - 1 {
                    (screen.height - y_offset).max(1)
                } else {
                    base_height
                };

                result.push(Placement {
                    window,
                    rect: Rect {
                        x: screen.x + master_width + gap,
                        y: screen.y + y_offset,
                        width: (stack_width - gap).max(1),
                        height,
                    },
                });
            }
        }
        Layout::MasterStack | Layout::Columns => {
            let available = screen.width - gap * (count as i32 - 1);
            let base_width = (available / count as i32).max(1);

            for (index, &window) in windows.iter().enumerate() {
                let x_offset = index as i32 * (base_width + gap);
                let width = if index == count - 1 {
                    (screen.width - x_offset).max(1)
                } else {
                    base_width
                };

                result.push(Placement {
                    window,
                    rect: Rect {
                        x: screen.x + x_offset,
                        y: screen.y,
                        width,
                        height: screen.height,
                    },
                });
            }
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Rect = Rect {
        x: 0,
        y: 0,
        width: 1200,
        height: 800,
    };

    #[test]
    fn empty_workspace_has_no_placements() {
        assert!(arrange(&[], SCREEN, Layout::MasterStack, 8).is_empty());
    }

    #[test]
    fn one_window_fills_screen() {
        let result = arrange(&[1], SCREEN, Layout::MasterStack, 8);
        assert_eq!(result[0].rect, SCREEN);
    }

    #[test]
    fn master_stack_places_all_windows() {
        let result = arrange(&[1, 2, 3], SCREEN, Layout::MasterStack, 8);
        assert_eq!(result.len(), 3);
        assert_eq!(result[0].rect.width, 712);
        assert!(result[1].rect.x > result[0].rect.x);
    }

    #[test]
    fn monocle_overlaps_windows() {
        let result = arrange(&[1, 2], SCREEN, Layout::Monocle, 8);
        assert_eq!(result[0].rect, result[1].rect);
    }

    #[test]
    fn columns_divide_screen() {
        let result = arrange(&[1, 2, 3], SCREEN, Layout::Columns, 0);
        assert_eq!(result.len(), 3);
        assert_eq!(result[0].rect.width, 400);
    }
}
