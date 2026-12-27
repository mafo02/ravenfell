use std::collections::HashMap;

use bevy::math::Vec3;

pub const VERSION: &str = "rock-v1";

#[derive(Clone, Copy, Debug)]
pub struct Parameters {
    pub seed: u64,
    pub dimensions: Vec3,
    pub subdivision: u8,
    pub roughness: f32,
}

#[derive(Debug, PartialEq)]
pub struct Geometry {
    pub positions: Vec<Vec3>,
    pub triangles: Vec<[u32; 3]>,
}

pub fn generate(parameters: Parameters) -> Result<Geometry, &'static str> {
    let Parameters {
        seed,
        dimensions,
        subdivision,
        roughness,
    } = parameters;
    if !dimensions.is_finite() || dimensions.min_element() < 0.25 || dimensions.max_element() > 3.0
    {
        return Err("rock dimensions must each be finite and within 0.25–3.0 m");
    }
    if !(1..=3).contains(&subdivision) {
        return Err("rock subdivision must be 1, 2 or 3");
    }
    if !(0.0..=1.0).contains(&roughness) {
        return Err("rock roughness must be finite and within 0–1");
    }

    let mut geometry = icosahedron();
    for _ in 0..subdivision {
        geometry.subdivide();
    }

    let mut random = SplitMix64(seed);
    let mut planes = [Vec3::ZERO; 9];
    for plane in &mut planes {
        // Uniform direction on the sphere and an independent plane offset.
        let y = 2.0 * random.unit() - 1.0;
        let (sin, cos) = (std::f32::consts::TAU * random.unit()).sin_cos();
        let horizontal = (1.0 - y * y).sqrt();
        let offset = 0.40 + 0.38 * random.unit();
        *plane = Vec3::new(horizontal * cos, y, horizontal * sin) / offset;
    }
    let tilt = Vec3::new(
        random.unit() - 0.5,
        random.unit() - 0.5,
        random.unit() - 0.5,
    );

    let cut_weight = roughness * (2.0 - roughness);
    for position in &mut geometry.positions {
        // Clip the radial field against broad planes. Adjacent directions see
        // the same cuts even when sampled at a different subdivision level.
        // The extra lower plane gives the stone a less rounded underside.
        let inverse_radius = planes
            .iter()
            .map(|plane| plane.dot(*position))
            .fold(1.0_f32.max(-position.y / 0.60), f32::max);
        let radius = (1.0 + 0.24 * roughness * tilt.dot(*position))
            / (1.0 + cut_weight * (inverse_radius - 1.0));
        // Positive radial scales preserve the face cones around the interior.
        *position *= radius;
    }

    let (min, max) = geometry.bounds();
    let anchor = Vec3::new((min.x + max.x) * 0.5, min.y, (min.z + max.z) * 0.5);
    let scale = dimensions / (max - min);
    for position in &mut geometry.positions {
        *position = (*position - anchor) * scale;
    }
    Ok(geometry)
}

fn icosahedron() -> Geometry {
    let phi = (1.0 + 5.0_f32.sqrt()) * 0.5;
    let positions = [
        [-1.0, phi, 0.0],
        [1.0, phi, 0.0],
        [-1.0, -phi, 0.0],
        [1.0, -phi, 0.0],
        [0.0, -1.0, phi],
        [0.0, 1.0, phi],
        [0.0, -1.0, -phi],
        [0.0, 1.0, -phi],
        [phi, 0.0, -1.0],
        [phi, 0.0, 1.0],
        [-phi, 0.0, -1.0],
        [-phi, 0.0, 1.0],
    ]
    .map(|point| Vec3::from_array(point).normalize())
    .to_vec();
    let triangles = vec![
        [0, 11, 5],
        [0, 5, 1],
        [0, 1, 7],
        [0, 7, 10],
        [0, 10, 11],
        [1, 5, 9],
        [5, 11, 4],
        [11, 10, 2],
        [10, 7, 6],
        [7, 1, 8],
        [3, 9, 4],
        [3, 4, 2],
        [3, 2, 6],
        [3, 6, 8],
        [3, 8, 9],
        [4, 9, 5],
        [2, 4, 11],
        [6, 2, 10],
        [8, 6, 7],
        [9, 8, 1],
    ];
    Geometry {
        positions,
        triangles,
    }
}

impl Geometry {
    fn subdivide(&mut self) {
        let faces = std::mem::take(&mut self.triangles);
        let mut midpoints = HashMap::with_capacity(faces.len() * 3 / 2);
        let mut midpoint = |a: u32, b: u32| {
            *midpoints.entry((a.min(b), a.max(b))).or_insert_with(|| {
                let position =
                    (self.positions[a as usize] + self.positions[b as usize]).normalize();
                let index = self.positions.len() as u32;
                self.positions.push(position);
                index
            })
        };
        self.triangles.reserve(faces.len() * 4);
        for [a, b, c] in faces {
            let ab = midpoint(a, b);
            let bc = midpoint(b, c);
            let ca = midpoint(c, a);
            self.triangles
                .extend([[a, ab, ca], [b, bc, ab], [c, ca, bc], [ab, bc, ca]]);
        }
    }

    fn bounds(&self) -> (Vec3, Vec3) {
        let first = self.positions[0];
        self.positions
            .iter()
            .fold((first, first), |(min, max), &position| {
                (min.min(position), max.max(position))
            })
    }

    pub fn face_normal(&self, face: [u32; 3]) -> Vec3 {
        let [a, b, c] = face.map(|index| self.positions[index as usize]);
        (b - a).cross(c - a)
    }
}

struct SplitMix64(u64);

impl SplitMix64 {
    fn unit(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut bits = self.0;
        bits = (bits ^ (bits >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        bits = (bits ^ (bits >> 27)).wrapping_mul(0x94d049bb133111eb);
        bits ^= bits >> 31;
        (bits >> 40) as f32 / 16_777_216.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parameters() -> Parameters {
        Parameters {
            seed: 42,
            dimensions: Vec3::new(1.5, 1.1, 1.0),
            subdivision: 2,
            roughness: 0.65,
        }
    }

    #[test]
    fn seed_and_roughness_change_geometry_reproducibly() {
        let parameters = parameters();
        let geometry = generate(parameters).unwrap();
        assert_eq!(geometry, generate(parameters).unwrap());
        let next_seed = Parameters {
            seed: 43,
            ..parameters
        };
        assert_ne!(geometry.positions, generate(next_seed).unwrap().positions);
        let weathered = Parameters {
            roughness: 0.20,
            ..parameters
        };
        assert_ne!(geometry.positions, generate(weathered).unwrap().positions);
        let undeformed = Parameters {
            roughness: 0.0,
            ..parameters
        };
        assert_eq!(
            generate(undeformed).unwrap(),
            generate(Parameters {
                seed: u64::MAX,
                ..undeformed
            })
            .unwrap()
        );
    }

    #[test]
    fn valid_settings_preserve_closed_outward_topology_and_bounds() {
        for (subdivision, vertices, triangles) in [(1, 42, 80), (2, 162, 320), (3, 642, 1280)] {
            for seed in [0, 42, 43, 44, u64::MAX] {
                for roughness in [0.0, 0.20, 0.65, 1.0] {
                    for dimensions in [
                        Vec3::splat(0.25),
                        Vec3::splat(3.0),
                        Vec3::new(1.2, 0.8, 1.0),
                        Vec3::new(1.5, 1.1, 1.0),
                        Vec3::new(0.25, 3.0, 1.0),
                    ] {
                        let geometry = generate(Parameters {
                            seed,
                            dimensions,
                            subdivision,
                            roughness,
                        })
                        .unwrap();
                        assert_eq!(geometry.positions.len(), vertices);
                        assert_eq!(geometry.triangles.len(), triangles);
                        assert!(
                            geometry
                                .positions
                                .iter()
                                .all(|position| position.is_finite())
                        );
                        let (min, max) = geometry.bounds();
                        assert!(dimensions.abs_diff_eq(max - min, 1e-6));
                        assert!((min.x + max.x).abs() < 1e-6);
                        assert!((min.z + max.z).abs() < 1e-6);
                        assert_eq!(min.y, 0.0);

                        // Base vertices 0 and 3 lie on opposite radial rays.
                        // Their segment crosses the interior even after fitting.
                        let interior = (geometry.positions[0] + geometry.positions[3]) * 0.5;
                        let mut edges = HashMap::<_, (usize, i32)>::new();
                        for &[a, b, c] in &geometry.triangles {
                            assert!([a, b, c].iter().all(|&index| (index as usize) < vertices));
                            let normal = geometry.face_normal([a, b, c]);
                            assert!(normal.length_squared() > 0.0);
                            assert!(normal.dot(geometry.positions[a as usize] - interior) > 0.0);
                            for (from, to) in [(a, b), (b, c), (c, a)] {
                                let (count, orientation) =
                                    edges.entry((from.min(to), from.max(to))).or_default();
                                *count += 1;
                                *orientation += if from < to { 1 } else { -1 };
                            }
                        }
                        assert!(
                            edges
                                .values()
                                .all(|&(count, orientation)| count == 2 && orientation == 0)
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn invalid_inputs_are_rejected() {
        let parameters = parameters();
        for subdivision in [0, 4, u8::MAX] {
            assert!(
                generate(Parameters {
                    subdivision,
                    ..parameters
                })
                .is_err()
            );
        }
        for roughness in [-0.01, 1.01, f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            assert!(
                generate(Parameters {
                    roughness,
                    ..parameters
                })
                .is_err()
            );
        }
        for value in [
            0.0,
            -0.5,
            0.24,
            3.01,
            f32::NAN,
            f32::INFINITY,
            f32::NEG_INFINITY,
        ] {
            for axis in 0..3 {
                let mut dimensions = parameters.dimensions;
                dimensions[axis] = value;
                assert!(
                    generate(Parameters {
                        dimensions,
                        ..parameters
                    })
                    .is_err()
                );
            }
        }
    }
}
