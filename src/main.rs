use std::time::Duration;

use anyhow::Result;
use global_hotkey::{
    GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
    hotkey::{Code, HotKey, Modifiers},
};
use iced::{
    Element,
    Length::Fill,
    Subscription, Task,
    futures::{SinkExt, Stream},
    stream::channel,
    widget::{self, text_editor},
    window::{self, Level, Mode},
};

struct Scratchpad {
    content: text_editor::Content,
    _hotkey_manager: GlobalHotKeyManager,
}

#[derive(Debug, Clone)]
enum Message {
    Edit(text_editor::Action),
    Toggled,
}

fn main() -> Result<()> {
    iced::application("scratchpad", update, view)
        .centered()
        .level(Level::AlwaysOnTop)
        .window_size((300.0, 200.0))
        .subscription(subscription)
        .run_with(new)?;

    Ok(())
}

fn new() -> (Scratchpad, Task<Message>) {
    let manager = GlobalHotKeyManager::new().unwrap();
    let hotkey = HotKey::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyX);
    manager.register(hotkey).unwrap();
    (
        Scratchpad {
            content: text_editor::Content::default(),
            _hotkey_manager: manager,
        },
        widget::focus_next(),
    )
}

fn update(scratchpad: &mut Scratchpad, message: Message) -> Task<Message> {
    match message {
        Message::Edit(action) => {
            scratchpad.content.perform(action);
            Task::none()
        }
        Message::Toggled => window::get_latest().and_then(|id| {
            window::get_mode(id).then(move |mode| {
                window::change_mode(
                    id,
                    match mode {
                        Mode::Hidden => Mode::Windowed,
                        _ => Mode::Hidden,
                    },
                )
            })
        }),
    }
}

fn view(scratchpad: &Scratchpad) -> Element<'_, Message> {
    text_editor(&scratchpad.content)
        .placeholder("type something here...")
        .on_action(Message::Edit)
        .height(Fill)
        .into()
}

fn subscription(_scratchpad: &Scratchpad) -> Subscription<Message> {
    Subscription::run(hotkey)
}

fn hotkey() -> impl Stream<Item = Message> {
    channel(32, |mut sender| async move {
        let receiver = GlobalHotKeyEvent::receiver();
        loop {
            if let Ok(event) = receiver.try_recv()
                && event.state == HotKeyState::Released
            {
                sender.send(Message::Toggled).await.unwrap();
            }
            async_std::task::sleep(Duration::from_millis(50)).await;
        }
    })
}
