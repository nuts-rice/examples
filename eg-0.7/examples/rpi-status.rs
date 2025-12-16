//Status indicators for the following: shows each for a few seconds
//memory -> memory usage -> code health status for sdr db
/*

  ┌─────────────────────────────────────┐
  │   Raspberry Pi Cluster (3-4 nodes)  │
  │                                      │
  │  ┌──────┐  ┌──────┐  ┌──────┐      │
  │  │ Node │  │ Node │  │ Node │      │
  │  │  1   │  │  2   │  │  3   │      │
  │  └──┬───┘  └──┬───┘  └──┬───┘      │
  │     └─────────┴─────────┘          │
  │              │                      │
  │         Cluster LAN                 │
  └─────────────┬───────────────────────┘
                │
           HTTP/REST API
                │
  ┌─────────────▼───────────────────────┐
  │  Display Node (Raspberry Pi)        │
  │  ┌────────────────────────────┐    │
  │  │  Status Monitor Binary      │    │
  │  │  (Rust + Ratatui)          │    │
  │  │  - Polls cluster APIs      │    │
  │  │  - Aggregates metrics      │    │
  │  │  - Renders to TFT          │    │
  │  └────────┬───────────────────┘    │
  │           │                         │
  │  ┌────────▼──────────────────┐     │
  │  │  Mousefood Backend         │     │
  │  │  (embedded-graphics)       │     │
  │  └────────┬───────────────────┘     │
  │           │                         │
  │  ┌────────▼──────────────────┐     │
  │  │  TFT Driver (ST7789/etc)  │     │
  │  └────────┬───────────────────┘     │
  │           │ SPI                     │
  │  ┌────────▼──────────────────┐     │
  │  │   2.8" TFT Display         │     │
  │  │   (320x240 or 240x320)     │     │
  │  └───────────────────────────┘     │
  └─────────────────────────────────────┘
*/
use embedded_graphics::{
    mono_font::{ascii::FONT_6X10, MonoTextStyle},
    pixelcolor::BinaryColor,
    prelude::*,
    primitives::{
        Circle, PrimitiveStyle, PrimitiveStyleBuilder, Rectangle, StrokeAlignment, Triangle,
    },

    text::{Alignment, Text},
};
use embedded_graphics_simulator::{
    BinaryColorTheme, OutputSettingsBuilder, SimulatorDisplay, Window,
};
use crate::MousefoodBackend;


struct ClusterMetrics {
    dummy_status: String,
    //nodes: Vec<NodeStatus>,
    // db_stats: DatabaseStats,
    //  signal_stats: SignalStats,
    //  system_stats: SystemStats,
}

fn render_status<B: Backend>(frame: &mut Frame<B>, metrics: &ClusterMetrics) {
      // Reuse existing widget patterns from src/main.rs
      let chunks = Layout::default()
          .direction(Direction::Vertical)
          .constraints([
              Constraint::Length(3),  // Header
              Constraint::Length(2),  // Cluster health
              Constraint::Min(10),    // Main content
              Constraint::Length(3),  // System stats
          ])
          .split(frame.area());

      // Render widgets...
  }
async fn collect_metrics(api_urls: &[String]) -> ClusterMetrics {
      // Poll /health endpoints
      // Poll /logs with aggregation queries
      // Collect system metrics (sysinfo crate)
      ClusterMetrics {
          dummy_status: "test status message", 
      }
  }


fn main() -> Result<(), std::convert::Infallible> {
    // Create a new simulator display with 128x64 pixels.
    let mut display: SimulatorDisplay<BinaryColor> = SimulatorDisplay::new(Size::new(128, 64));

    let backend = MousefoodBackend::new(display);
    let mut terminal = Terminal::new(backend);

    // Create styles used by the drawing operations.
    let thin_stroke = PrimitiveStyle::with_stroke(BinaryColor::On, 1);
    let thick_stroke = PrimitiveStyle::with_stroke(BinaryColor::On, 3);
    let border_stroke = PrimitiveStyleBuilder::new()
        .stroke_color(BinaryColor::On)
        .stroke_width(3)
        .stroke_alignment(StrokeAlignment::Inside)
        .build();
    let fill = PrimitiveStyle::with_fill(BinaryColor::On);
    let character_style = MonoTextStyle::new(&FONT_6X10, BinaryColor::On);

    let yoffset = 14;

    // Draw a 3px wide outline around the display.
    display
        .bounding_box()
        .into_styled(border_stroke)
        .draw(&mut display)?;

    // Draw a triangle.
    Triangle::new(
        Point::new(16, 16 + yoffset),
        Point::new(16 + 16, 16 + yoffset),
        Point::new(16 + 8, yoffset),
    )
    .into_styled(thin_stroke)
    .draw(&mut display)?;

    // Draw a filled square
    Rectangle::new(Point::new(52, yoffset), Size::new(16, 16))
        .into_styled(fill)
        .draw(&mut display)?;

    // Draw a circle with a 3px wide stroke.
    Circle::new(Point::new(88, yoffset), 17)
        .into_styled(thick_stroke)
        .draw(&mut display)?;

    // Draw centered text.
    Text::with_alignment(
        text,
        display.bounding_box().center() + Point::new(0, 15),
        character_style,
        Alignment::Top,
    )
    .draw(&mut display)?;
     loop {
          // Collect metrics every 5 seconds
          let metrics = collect_metrics(&api_urls).await?;

          // Render to TFT
          terminal.draw(|f| render_status(f, &metrics))?;

          tokio::time::sleep(Duration::from_secs(5)).await;
      }

    let output_settings = OutputSettingsBuilder::new()
        .theme(BinaryColorTheme::OledBlue)
        .build();
    Window::new("Hello World", &output_settings).show_static(&display);

    Ok(())
}
