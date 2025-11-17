use iced::widget::{center_y, column, container, row, text};
use iced::{Center, Element, Fill};

#[derive(Default)]
struct AppState {
    value: i32,
}

enum Message {}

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

fn update(_app_state: &mut AppState, _message: Message) {}

fn view(_app_state: &'_ AppState) -> Element<'_, Message> {
    let sidebar = center_y(
        column![text("Move me")]
            .spacing(40)
            .padding(10)
            .width(200)
            .align_x(Center),
    )
    .style(container::rounded_box);

    let content = column![row![container(text("Drop Zone")).center(Fill)],]
        .spacing(40)
        .align_x(Center)
        .width(Fill)
        .height(Fill);

    column![row![sidebar, content]].into()
}
