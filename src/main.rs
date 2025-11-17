use iced::widget::{Id, center_y, column, container, row, text};
use iced::{Center, Element, Fill, Point, Rectangle, Task};
use iced_drop::droppable;

#[derive(Default)]
struct AppState {
    value: i32,
}

#[derive(Debug, Clone)]
enum Message {
    Drop(Point, Rectangle),
    HandleZonesFound(Vec<(Id, Rectangle)>),
}

pub fn main() -> iced::Result {
    iced::application(AppState::bootstrap, update, view)
        .title("Iced Drop Example")
        .centered()
        .run()
}

impl AppState {
    fn bootstrap() -> Self {
        AppState { value: 42 }
    }
}

fn update(_app_state: &mut AppState, message: Message) -> Task<Message> {
    match message {
        Message::Drop(point, _bounds) => {
            return iced_drop::zones_on_point(
                move |zones| Message::HandleZonesFound(zones),
                point,
                None,
                None,
            );
        }
        Message::HandleZonesFound(zones) => {
            if let Some((zone, point)) = zones.first() {
                println!("Dropped on zone: {:?} at point: {:?}", zone, point);
            }
        }
    }
    Task::none()
}

fn view(_app_state: &'_ AppState) -> Element<'_, Message> {
    let sidebar = center_y(
        column![
            droppable(text("Drag me"))
                .on_drop(move |point, rect| Message::Drop(point, rect))
                .drag_hide(true)
        ]
        .spacing(40)
        .padding(10)
        .width(200)
        .align_x(Center),
    )
    .style(container::primary);

    let content = column![row![
        container(text("Drop Zone"))
            .center(Fill)
            .id(Id::new("drop_zone"))
            .style(container::secondary),
        container(text("Another Drop Zone"))
            .center(Fill)
            .id(Id::new("another_drop_zone"))
            .style(container::bordered_box)
    ]]
    .spacing(40)
    .align_x(Center)
    .width(Fill)
    .height(Fill);

    column![row![sidebar, content]].into()
}
