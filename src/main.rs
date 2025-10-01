//use rand::prelude::*;
//use rand_distr::Normal;
//use rand_distr::num_traits::FloatConst;
use std::time::Instant;
#[derive(Debug)]
struct SingleVariableKalmanFilter {
    x_k: f32, // Current Estimate
    p_k: f32, // Variance of current estimate
    r_k: f32, // Measurement variance
    h_k: f32, // Factor to turn state into measurement
    k_k: f32, // Kalman gain
    z_k: f32, // Last measurement
    q_k: f32, // Process noise (uncertainty in estimate)
}

impl SingleVariableKalmanFilter {
    fn correct(&mut self, z_k: f32, r_k: Option<f32>, h_k: Option<f32>) {
        if let Some(r_k) = r_k {
            self.r_k = r_k;
        }

        if let Some(h_k) = h_k {
            self.h_k = h_k;
        }
        self.z_k = z_k;

        self.k_k = self.p_k * self.h_k / (self.h_k * self.p_k * self.h_k + self.r_k);
        self.x_k = self.x_k + self.k_k * (self.z_k - self.h_k * self.x_k);
        self.p_k = (1. - self.k_k * self.h_k) * self.p_k;
    }

    fn predict(&mut self, q_k: Option<f32>) {
        if let Some(q_k) = q_k {
            self.q_k = q_k;
        }
        self.p_k = self.p_k + self.q_k;
    }
}

struct BpmTapEstimator {
    t_last: Option<Instant>,
    num_taps: u32,
    estimator: SingleVariableKalmanFilter,
}

impl BpmTapEstimator {
    fn new() -> Self {
        BpmTapEstimator {
            t_last: None,
            num_taps: 0,
            estimator: SingleVariableKalmanFilter {
                x_k: 0.5,
                p_k: 2.0,
                r_k: 0.08,
                h_k: 1.0,
                k_k: 0.0,
                z_k: 0.0,
                q_k: 0.0,
            },
        }
    }

    fn tap(&mut self, tap_time: Instant) {
        if self.t_last.is_none() {
            self.t_last = Some(tap_time);
            return;
        }

        let t_since_last = (tap_time - self.t_last.unwrap()).as_secs_f32();
        println!("{}", t_since_last);
        self.estimator.predict(None);
        self.estimator.correct(t_since_last, None, None);
        self.t_last = Some(tap_time);
    }

    fn bpm(&self) -> f32 {
        60. / self.estimator.x_k
    }

    fn bpmrange(&self) -> (f32, f32) {
        let t_max = self.estimator.x_k + 1.645 * self.estimator.p_k;
        let t_min = self.estimator.x_k - 1.645 * self.estimator.p_k;
        (60. / t_max, 60. / t_min)
    }
}

/*fn main() {
    let mut rng = rand::rng();
    let normal = Normal::new(0.0, 800.0 / 52.).unwrap();
    let ppm = -42.23;
    let mut kalman = SingleVariableKalmanFilter {
        x_k: 0.,
        p_k: 100.,
        r_k: (800.0 / 52. as f32).powf(2.0),
        h_k: 46.,
        k_k: 0.,
        z_k: 0.,
        q_k: (52. / 800.0 as f32).powf(2.0),
    };
    let mut phi: f32 = 0.;
    loop {
        let cppm = (ppm + 100. * (2. * 3.1415 * phi as f32).sin());
        //let cppm = ppm + 20. * phi.round();
        let sample = 46. * cppm + normal.sample(&mut rng);
        kalman.correct(sample, None, None);
        kalman.predict(None);
        println!("{:?}", kalman);
        println!("{} : {}", cppm, kalman.x_k);
        phi += 0.000001;
    }
}*/

const AREA_WIDTH: u32 = 80;
const AREA_HEIGHT: u32 = 11;
const FACE: &str = "👾";

/*#[component]
fn Example(mut hooks: Hooks) -> impl Into<AnyElement<'static>> {
    let mut system = hooks.use_context_mut::<SystemContext>();
    let mut bpm_estimator = hooks.use_state(|| BpmTapEstimator::new());
    let mut should_exit = hooks.use_state(|| false);

    hooks.use_terminal_events({
        move |event| match event {
            TerminalEvent::Key(KeyEvent { code, kind, .. }) if kind == KeyEventKind::Press => {
                match code {
                    KeyCode::Char('q') => should_exit.set(true),
                    KeyCode::Char(' ') => {
                        let now = Instant::now();
                        bpm_estimator.write().tap(now);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    });

    if should_exit.get() {
        system.exit();
    }

    let bpm = bpm_estimator.read().bpm();
    let range = bpm_estimator.read().bpmrange();

    element! {
        View(
            flex_direction: FlexDirection::Column,
            padding: 2,
            align_items: AlignItems::Center
        ) {
            Text(content: format!("{} BPM ({} - {})", bpm, range.0, range.1))
            /*View(
                border_style: BorderStyle::Round,
                border_color: Color::Green,
                height: AREA_HEIGHT + 2,
                width: AREA_WIDTH + 2,
            ) {
                #(if should_exit.get() {
                    element! {
                        View(
                            width: 100pct,
                            height: 100pct,
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                        ) {
                            Text(content: format!("Goodbye! {}", FACE))
                        }
                    }
                } else {
                    element! {
                        View(
                            padding_left: 0,
                            padding_top: 0,
                        ) {
                            Text(content: FACE)
                        }
                    }
                })
            }*/
        }
    }
}

fn main() {
    smol::block_on(element!(Example).render_loop()).unwrap();
}
*/

fn main() {}
