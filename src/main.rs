use std::f64::consts::PI;

const SCREEN_WIDTH:  usize = 48;
const SCREEN_HEIGHT: usize = 48;

const THETA_SPACING: f64 = 0.07;
const PHI_SPACING:   f64 = 0.02;

const R1: f64 = 1.0;
const R2: f64 = 2.0;
const K2: f64 = 5.0;
const K1: f64 = (SCREEN_WIDTH as f64 * K2 * 3.0) / (8.0 * (R1 + R2));

fn render_frame(a: f64, b: f64) -> Vec<Vec<char>> {
    // Precompute sin / cos of a and b
    let cos_a: f64 = a.cos();
    let sin_a: f64 = a.sin();
    let cos_b: f64 = b.cos();
    let sin_b: f64 = b.sin();

    let mut output:  Vec<Vec<char>> = vec![vec![' '; SCREEN_HEIGHT]; SCREEN_WIDTH];
    let mut zbuffer: Vec<Vec<f64>>  = vec![vec![0.0; SCREEN_HEIGHT]; SCREEN_WIDTH];
    
    // Theta goes around the cross-section of the circle of a torus
    let mut theta: f64 = 0.0;
    while theta < (2.0 * PI) {
        // Precompute sin / cos of theta
        let cos_theta: f64 = theta.cos();
        let sin_theta: f64 = theta.sin();

        // Phi goes around the centre of revolution of a tourus
        let mut phi: f64 = 0.0;
        while phi < (2.0 * PI) {
            // Precompute sin / cos of phi
            let cos_phi: f64 = phi.cos();
            let sin_phi: f64 = phi.sin();

            // The (x, y) coordinate of the circle, before revolution
            let circle_2d_x: f64 = R2 + (R1 * cos_theta);
            let circle_2d_y: f64 = R1 * sin_theta;

            // Final 3D (x, y, z) coordinate after rotation
            let circle_3d_x: f64 = circle_2d_x * ((cos_b * cos_phi) + (sin_a * sin_b * sin_phi)) - circle_2d_y * cos_a * sin_b;
            let circle_3d_y: f64 = circle_2d_x * ((sin_b * cos_phi) - (sin_a * cos_b * sin_phi)) + circle_2d_y * cos_a * cos_b;
            let circle_3d_z: f64 = K2 + (cos_a * circle_2d_x * sin_phi) + (circle_2d_y * sin_a);
            let circle_3d_ooz: f64 = 1.0 / circle_3d_z;
            
            // Projection of (x, y)
            let projection_x_f = SCREEN_WIDTH as f64 / 2.0 + K1 * circle_3d_ooz * circle_3d_x;
            let projection_y_f = SCREEN_HEIGHT as f64 / 2.0 - K1 * circle_3d_ooz * circle_3d_y;

            // Check bounds (Original donut.c does not do this but rust is much stricter)
            if projection_x_f < 0.0 || projection_x_f >= SCREEN_WIDTH as f64
                || projection_y_f < 0.0 || projection_y_f >= SCREEN_HEIGHT as f64 {
                phi += PHI_SPACING;
                continue;
            }

            let projection_x = projection_x_f as usize;
            let projection_y = projection_y_f as usize;

            // Calculate luminance
            // Ranges from -sqrt(2) to +sqrt(2)
            let luminance: f64 = (cos_phi * cos_theta * sin_b)
                - (cos_a * cos_theta * sin_phi)
                - (sin_a * sin_theta)
                + (cos_b * ((cos_a * sin_theta) - (cos_theta * sin_a * sin_phi)));

            // If luminance < 0 it is facing away from the viewport
            if luminance > 0.0 {
                // Test against zbuffer
                // larger 1/z means pixel is closer that has been plotted
                if circle_3d_ooz > zbuffer[projection_x][projection_y] {
                    zbuffer[projection_x][projection_y] = circle_3d_ooz;

                    // Luminance index is in range ~1..11 (8*sqrt(2) = 11.3)
                    let luminance_index: usize = (luminance * 8.0) as usize;

                    // Set luminance chars as byte string
                    // indexing gives u8 so cast as char
                    let luminance_chars = b".,-~:;=!*#$@";
                    
                    // Look at corresponding character to luminance
                    output[projection_x][projection_y] = luminance_chars[luminance_index] as char;
                }
            
            }
            phi += PHI_SPACING;
        }
        theta += THETA_SPACING;
    }
    output
}

fn main() {

    let mut input_a: f64 = 1.0;
    let mut input_b: f64 = 2.0;

    loop {
        let output = render_frame(input_a, input_b);
    
        print!("\x1b[H");
        for i in 0..SCREEN_HEIGHT {
            let row: String = output[i].iter().collect();
            println!("{}", row);
        }

        input_a += 0.01;
        input_b += 0.01;

        std::thread::sleep(std::time::Duration::from_millis(8));

    }
    
}
