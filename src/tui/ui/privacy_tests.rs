use super::chrome_tests::test_app;
use crate::tui::app::{App, Modal};
use crate::tui::bids::Section as BidsSection;
use crate::tui::data::test_models;
use crate::tui::format;
use crate::tui::settings::{self, Theme};
use crate::tui::workspace::{PaneId, Preset};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;

const HOLDING_QTY: &str = "7777";
const HOLDING_AVG: &str = "1,234.56";
const HOLDING_LTP: &str = "1,500.25";
const POSITION_QTY: &str = "4321";
const POSITION_AVG: &str = "2,345.67";
const AUCTION_QTY: &str = "6543";
const AUCTION_AVG: &str = "3,456.78";
const MARGIN: &str = "9,87,654.32";
const SIZES: [(u16, u16); 3] = [(80, 24), (140, 40), (200, 50)];

fn funded_app(hidden: bool) -> App {
    let mut app = test_app();
    app.privacy = hidden;
    app.margin_available = Some(987_654.32);
    app.funds = Some(test_models::funds());

    let mut holding = test_models::holding();
    holding.tradingsymbol = "SECRET".into();
    holding.exchange = "NSE".into();
    holding.instrument_token = 1;
    holding.quantity = 7777;
    holding.t1_quantity = 0;
    holding.collateral_quantity = 0;
    holding.mtf = None;
    holding.average_price = 1234.56;
    holding.last_price = 1500.25;
    holding.close_price = 1490.0;
    holding.day_change = Some(10.25);
    holding.discrepancy = false;
    app.holdings = Some(vec![holding]);

    let mut position = test_models::position();
    position.tradingsymbol = "HIDDEN".into();
    position.exchange = "NSE".into();
    position.instrument_token = 2;
    position.product = "MIS".into();
    position.quantity = 4321;
    position.overnight_quantity = 0;
    position.average_price = 2345.67;
    position.last_price = 2400.5;
    position.close_price = 2390.0;
    position.pnl = 236_900.0;
    position.multiplier = 1.0;
    let mut positions = test_models::positions();
    positions.net = vec![position];
    app.positions = Some(positions);

    let mut fund = test_models::mf();
    fund.quantity = 5555.5;
    fund.average_price = 77.77;
    app.mf_holdings = Some(vec![fund]);

    let mut auction = test_models::auction();
    auction.exchange = "NSE".into();
    auction.tradingsymbol = "AUCTIONED".into();
    auction.instrument_token = 3;
    auction.quantity = 6543;
    auction.t1_quantity = 0;
    auction.collateral_quantity = 0;
    auction.average_price = 3456.78;
    auction.last_price = 3500.0;
    auction.discrepancy = false;
    app.auctions = Some(vec![auction]);
    app
}

fn render(app: &App, (width, height): (u16, u16)) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal
        .draw(|frame| crate::tui::ui::draw(frame, app))
        .unwrap();
    terminal.backend().buffer().clone()
}

fn text(buffer: &Buffer) -> String {
    let area = buffer.area;
    (0..area.height)
        .map(|y| {
            (0..area.width)
                .map(|x| buffer[(x, y)].symbol())
                .collect::<String>()
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn screen(app: &mut App, preset: Preset, size: (u16, u16)) -> String {
    app.set_workspace(preset);
    text(&render(app, size))
}

#[test]
fn balances_and_holdings_show_while_privacy_is_off() {
    let _guard = settings::theme_guard(Theme::DEFAULT);
    let mut app = funded_app(false);

    let overview = screen(&mut app, Preset::Overview, (200, 50));
    assert!(overview.contains(MARGIN), "{overview}");
    assert!(!overview.contains(format::HIDDEN), "{overview}");

    let portfolio = screen(&mut app, Preset::Portfolio, (200, 50));
    for shown in [HOLDING_QTY, HOLDING_AVG, POSITION_QTY, POSITION_AVG] {
        assert!(
            portfolio.contains(shown),
            "{shown} missing from\n{portfolio}"
        );
    }
}

#[test]
fn privacy_hides_every_amount_on_the_overview_and_portfolio_workspaces() {
    let _guard = settings::theme_guard(Theme::DEFAULT);
    let mut app = funded_app(true);

    for preset in [Preset::Overview, Preset::Portfolio] {
        for size in SIZES {
            let screen = screen(&mut app, preset, size);
            assert!(
                !screen.contains('₹'),
                "{preset:?} at {size:?} still shows a rupee amount:\n{screen}"
            );
            for secret in SECRETS {
                assert!(
                    !screen.contains(secret),
                    "{preset:?} at {size:?} still shows {secret}:\n{screen}"
                );
            }
        }
    }
}

const FUNDS_CASH: &str = "2,45,431.60";
const SECRETS: [&str; 10] = [
    AUCTION_QTY,
    AUCTION_AVG,
    HOLDING_QTY,
    HOLDING_AVG,
    POSITION_QTY,
    POSITION_AVG,
    MARGIN,
    FUNDS_CASH,
    "5555.5",
    "77.77",
];

fn pane_screen(pane: PaneId, hidden: bool) -> String {
    let mut app = funded_app(hidden);
    app.set_pane(pane);
    app.bids_pane.set_section(BidsSection::Auctions);
    text(&render(&app, (200, 50)))
}

#[test]
fn the_panes_together_show_every_secret_while_privacy_is_off() {
    let _guard = settings::theme_guard(Theme::DEFAULT);
    let screens: Vec<String> = PaneId::ALL
        .into_iter()
        .map(|pane| pane_screen(pane, false))
        .collect();

    for secret in SECRETS {
        assert!(
            screens.iter().any(|screen| screen.contains(secret)),
            "no pane shows {secret}, so the hidden sweep cannot prove it is masked"
        );
    }
}

#[test]
fn no_pane_shows_a_rupee_amount_or_a_holding_while_hidden() {
    let _guard = settings::theme_guard(Theme::DEFAULT);

    for pane in PaneId::ALL {
        let screen = pane_screen(pane, true);
        assert!(
            !screen.contains('₹'),
            "{pane:?} shows a rupee amount:\n{screen}"
        );
        for secret in SECRETS {
            assert!(
                !screen.contains(secret),
                "{pane:?} shows {secret}:\n{screen}"
            );
        }
    }
}

#[test]
fn privacy_leaves_market_prices_visible() {
    let _guard = settings::theme_guard(Theme::DEFAULT);
    let mut app = funded_app(true);

    let portfolio = screen(&mut app, Preset::Portfolio, (200, 50));
    assert!(portfolio.contains(HOLDING_LTP), "{portfolio}");
    assert!(portfolio.contains("SECRET"), "{portfolio}");
    assert!(portfolio.contains(format::HIDDEN), "{portfolio}");
}

#[test]
fn a_hidden_amount_does_not_show_a_gain_or_a_loss_in_colour() {
    let _guard = settings::theme_guard(Theme::DEFAULT);
    let mut app = funded_app(true);
    let (up, down) = (format::up(), format::down());

    for preset in [Preset::Overview, Preset::Portfolio] {
        app.set_workspace(preset);
        let buffer = render(&app, (200, 50));
        let area = buffer.area;
        for y in 0..area.height {
            for x in 0..area.width {
                let cell = &buffer[(x, y)];
                if cell.symbol() == "*" {
                    assert!(
                        cell.fg != up && cell.fg != down,
                        "{preset:?}: a mask at ({x}, {y}) is drawn in {:?}",
                        cell.fg
                    );
                }
            }
        }
    }
}

#[test]
fn the_funds_modal_hides_its_amounts() {
    let _guard = settings::theme_guard(Theme::DEFAULT);
    let mut shown = funded_app(false);
    shown.modals.push(Modal::Funds);
    assert!(text(&render(&shown, (140, 50))).contains("2,45,431.60"));

    let mut hidden = funded_app(true);
    hidden.modals.push(Modal::Funds);
    let screen = text(&render(&hidden, (140, 50)));
    assert!(!screen.contains("2,45,431.60"), "{screen}");
    assert!(!screen.contains('₹'), "{screen}");
    assert!(screen.contains(format::HIDDEN), "{screen}");
}

#[test]
fn the_header_says_when_privacy_is_on() {
    let _guard = settings::theme_guard(Theme::DEFAULT);
    let mut app = funded_app(true);
    let hidden = screen(&mut app, Preset::Overview, (200, 40));
    let header = hidden.lines().next().unwrap();
    assert!(header.contains("privacy on"), "{header}");
    assert!(header.contains("***** available"), "{header}");

    let mut app = funded_app(false);
    let shown = screen(&mut app, Preset::Overview, (200, 40));
    assert!(!shown.lines().next().unwrap().contains("privacy on"));
}

#[test]
fn an_unloaded_account_stays_blank_rather_than_masked() {
    let _guard = settings::theme_guard(Theme::DEFAULT);
    let mut app = test_app();
    app.privacy = true;
    let overview = screen(&mut app, Preset::Overview, (140, 40));
    assert!(!overview.contains(format::HIDDEN), "{overview}");
}

#[test]
fn tui_json_can_start_the_session_hidden() {
    let settings = settings::from_json(r#"{"privacy": true}"#);
    assert_eq!(settings.privacy, Some(true));
    assert_eq!(settings::from_json("{}").privacy, None);
}
