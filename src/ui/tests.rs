//! Тесты UI-виджетов и компоновки.

use super::*;
use crate::term::{Input, ScreenBuffer};


    #[test]
    fn split_fill_and_fixed() {
        let r = Rect::new(0, 0, 10, 10);
        let parts = r.split_v(&[Size::Fixed(2), Size::Fill, Size::Fixed(3)]);
        assert_eq!(parts.len(), 3);
        assert_eq!(parts[0], Rect::new(0, 0, 10, 2));
        assert_eq!(parts[1], Rect::new(0, 2, 10, 5));
        assert_eq!(parts[2], Rect::new(0, 7, 10, 3));
    }

    #[test]
    fn split_horizontal_percent() {
        let r = Rect::new(0, 0, 10, 4);
        let parts = r.split_h(&[Size::Percent(50), Size::Fill]);
        assert_eq!(parts[0].w, 5);
        assert_eq!(parts[1].w, 5);
    }

    #[test]
    fn centered_rect() {
        let area = Rect::new(0, 0, 20, 10);
        let c = area.centered(10, 4);
        assert_eq!(c, Rect::new(5, 3, 10, 4));
    }

    #[test]
    fn frame_draws_corners_and_title() {
        let mut buf = ScreenBuffer::new(12, 5);
        let r = Rect::new(0, 0, 12, 5);
        draw_frame(&mut buf, r, Some("Меню"), FrameStyle::double(palette::GOLD));
        assert_eq!(buf.cell(0, 0).ch, '╔');
        assert_eq!(buf.cell(11, 0).ch, '╗');
        assert_eq!(buf.cell(0, 4).ch, '╚');
        assert_eq!(buf.cell(11, 4).ch, '╝');
        let top: String = (0..12).map(|x| buf.cell(x, 0).ch).collect();
        assert!(top.contains("Меню"), "title missing: {}", top);
    }

    #[test]
    fn menu_navigation_skips_disabled() {
        let mut menu = Menu::new("Тест")
            .item("Первый")
            .item_disabled("Второй")
            .item("Третий");
        assert_eq!(menu.selected, 0);
        assert_eq!(menu.handle_input(Input::Down), MenuResult::None);
        assert_eq!(menu.selected, 2);
        assert_eq!(menu.handle_input(Input::Confirm), MenuResult::Selected(2));
    }

    #[test]
    fn menu_digit_hotkey() {
        let mut menu = Menu::new("Тест").item("A").item("B").item("C");
        assert_eq!(menu.handle_input(Input::Char('2')), MenuResult::Selected(1));
    }

    #[test]
    fn menu_cancel() {
        let mut menu = Menu::new("Тест").item("A");
        assert_eq!(menu.handle_input(Input::Back), MenuResult::Cancelled);
    }

    #[test]
    fn label_centers_text() {
        let mut buf = ScreenBuffer::new(9, 1);
        Label::new("abc")
            .align(Align::Center)
            .render(&mut buf, Rect::new(0, 0, 9, 1));
        assert_eq!(buf.cell(3, 0).ch, 'a');
        assert_eq!(buf.cell(5, 0).ch, 'c');
    }

    #[test]
    fn progress_bar_fills() {
        let mut buf = ScreenBuffer::new(14, 1);
        ProgressBar::new(5, 10).render(&mut buf, Rect::new(0, 0, 14, 1));
        let line: String = (0..14).map(|x| buf.cell(x, 0).ch).collect();
        assert!(line.contains('█'), "no filled part: {}", line);
        assert!(line.contains('░'), "no empty part: {}", line);
        assert!(line.contains("5/10"), "no numbers: {}", line);
    }

    #[test]
    fn dialog_buttons() {
        let mut d = Dialog::new("Вопрос")
            .line("Что делать?")
            .button("Да")
            .button("Нет");
        assert_eq!(d.handle_input(Input::Right), DialogResult::None);
        assert_eq!(d.handle_input(Input::Confirm), DialogResult::Button(1));
    }

    #[test]
    fn dialog_scrolls_long_text() {
        // Диалог с 40 строками в окне 10 строк: прокрутка меняет видимое окно.
        let mut d = Dialog::new("Справка");
        for i in 0..40 {
            d.lines.push(format!("строка-{:02}", i));
        }
        d.buttons.push("Назад".into());
        // Окно: 10 строк => видимых текстовых строк 10 - 1 (кнопка) = 9.
        let view = 9;
        assert_eq!(d.max_scroll(view), 40 - view);
        // Прокрутка вниз не выходит за максимум, вверх не уходит в минус.
        d.scroll_by(100, view);
        assert_eq!(d.scroll, 40 - view);
        d.scroll_by(-1000, view);
        assert_eq!(d.scroll, 0);
        // В отрисовке видно окно, начинающееся с прокрутки.
        d.scroll = 5;
        let mut buf = ScreenBuffer::new(30, 12);
        d.render(&mut buf, Rect::new(0, 0, 30, 12));
        let all: String = (0..30 * 12).map(|i| buf.cell(i % 30, i / 30).ch).collect();
        assert!(all.contains("строка-05"), "scroll window not applied:\n{}", all);
        assert!(!all.contains("строка-00"), "top lines must scroll away");
        // Короткий диалог не прокручивается.
        let short = Dialog::new("Короткий").line("одна строка").button("Ок");
        assert_eq!(short.max_scroll(view), 0);
    }

    #[test]
    fn theme_presets_are_distinct() {
        // Пресеты тем различаются и находятся по имени.
        assert_eq!(Theme::by_name("night"), Some(Theme::night()));
        assert_eq!(Theme::by_name("DAY"), Some(Theme::day()));
        assert_eq!(Theme::by_name("inferno"), Some(Theme::inferno()));
        assert_eq!(Theme::by_name("нет-такой"), None);
        assert_ne!(Theme::night().night, Theme::day().night);
        assert_ne!(Theme::day().gold, Theme::inferno().gold);
        assert_eq!(Theme::default(), Theme::night());
        // Ночная тема совпадает с палитрой по умолчанию.
        let n = Theme::night();
        assert_eq!(n.night, palette::NIGHT);
        assert_eq!(n.gold, palette::GOLD);
    }

    #[test]
    fn menu_renders_with_frame() {
        let mut buf = ScreenBuffer::new(24, 9);
        let menu = Menu::new("Пауза").items(["Продолжить", "Выход"]);
        menu.render_centered(&mut buf, Rect::new(0, 0, 24, 9));
        // Должны появиться символы рамки и выбранный пункт с курсором.
        let all: String = (0..24 * 9).map(|i| buf.cell(i % 24, i / 24).ch).collect();
        assert!(all.contains('╔'), "no frame in:\n{}", all);
        assert!(all.contains("Продолжить"), "no item in:\n{}", all);
    }
