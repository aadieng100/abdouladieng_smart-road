use rand::{thread_rng, Rng};
use sdl2::event::Event;
use sdl2::image::{InitFlag, LoadTexture};
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use sdl2::rect::Rect;
use sdl2::render::{Texture, TextureCreator, TextureQuery};
use sdl2::video::WindowContext;
use std::collections::HashMap;
use std::path::Path;
use std::thread;
use std::time::Duration;
use std::sync::atomic::{AtomicU32, Ordering};

static GLOBAL_COUNTER: AtomicU32 = AtomicU32::new(0);

pub struct Car<'a> {
    from: &'a str,
    route: usize,
    id: u32,
    speed: i32,
    texture: Texture<'a>,
    rect: Rect,
    angle: f64,
    turning: bool,
    in_intersection: bool,
    passed_intersection: bool,
    entry_intersection_time: u32,
    time_when_remove_from_canvas: u32,
    distance: u32,
    // velocity: u32,
}


fn start_incrementing_counter() {
    thread::spawn(move || {
        loop {
            thread::sleep(Duration::from_secs(1));
            GLOBAL_COUNTER.fetch_add(1, Ordering::SeqCst);
        }
    });
}


fn handle_key_event<'a>(
    map: &mut HashMap<String, Car<'a>>,
    texture_creator: &'a sdl2::render::TextureCreator<sdl2::video::WindowContext>,
    car_number: &mut u32,
    direction: &'a str,
) {
    let (car_texture, (car_position, route)) = generate_cars(direction, texture_creator);

    let distance_ok = map.values().all(|car| {
        if car.from == direction && car.route == route {
            match direction {
                "top" => car.rect.y() as i32 >= car_position.y() + 50,
                "bottom" => car.rect.y() as i32 <= car_position.y() - 50,
                "left" => car.rect.x() as i32 >= car_position.x() + 100,
                "right" => car.rect.x() as i32 <= car_position.x() - 100,
                _ => true, // Fallback case if direction is unknown
            }
        } else {
            true
        }
    });

    if distance_ok {
        *car_number += 1;
        map.insert(
            format!("key{}", car_number),
            Car {
                from: direction,
                route,
                id: *car_number,
                speed: 2,
                texture: car_texture,
                rect: car_position,
                angle: 0.0,
                turning: false,
                in_intersection: false,
                passed_intersection: false,
                entry_intersection_time: GLOBAL_COUNTER.load(Ordering::SeqCst),
                time_when_remove_from_canvas: 0,
                distance: 0,
                // velocity: 0,
            },
        );
        // if *min_v == 0 {
        //     *min_v = 2;
        // }
        // if *max_v == 0 {
        //     *max_v = 2;
        // }
    }
}


pub fn main() {
    let sdl_context = sdl2::init().unwrap();
    let video_subsystem = sdl_context.video().unwrap();
    sdl2::image::init(InitFlag::PNG | InitFlag::JPG).unwrap();
    let ttf_context = sdl2::ttf::init().unwrap();

    let window = video_subsystem
        .window("smart-road", 800, 600)
        .position_centered()
        .build()
        .unwrap();

    let mut canvas = window.into_canvas().build().unwrap();
    let texture_creator = canvas.texture_creator();

    let texture = texture_creator
        .load_texture("src/assets/crop_route.png")
        .unwrap();

    let mut event_pump = sdl_context.event_pump().unwrap();

    let mut map: HashMap<String, Car> = HashMap::new();
    let mut time_map: HashMap<u32, u32> = HashMap::new();
    let mut velocity_map: HashMap<u32, u32> = HashMap::new();

    // let mut min_velocity = 0;
    // let mut max_velocity = 0; 

    let mut car_number = 0;
    let mut random_mode = false;

    start_incrementing_counter();
    'running: loop {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => {
                    println!("Escape key pressed, exiting");
                    break 'running;
                }
                Event::KeyDown {
                    keycode: Some(Keycode::Down),
                    ..
                } => {
                    println!("Up arrow key pressed");
                    random_mode = false;
                    handle_key_event(&mut map, &texture_creator, &mut car_number, "top");
                }
                Event::KeyDown {
                    keycode: Some(Keycode::Up),
                    ..
                } => {
                    println!("Down arrow key pressed");
                    random_mode = false;
                    handle_key_event(&mut map, &texture_creator, &mut car_number, "bottom");
                }
                Event::KeyDown {
                    keycode: Some(Keycode::Right),
                    ..
                } => {
                    println!("Left arrow key pressed");
                    random_mode = false;
                    handle_key_event(&mut map, &texture_creator, &mut car_number, "left");
                }
                Event::KeyDown {
                    keycode: Some(Keycode::Left),
                    ..
                } => {
                    println!("Right arrow key pressed");
                    random_mode = false;
                    handle_key_event(&mut map, &texture_creator, &mut car_number, "right");
                }
                Event::KeyDown {
                    keycode: Some(Keycode::R),
                    ..
                } => {
                    println!("R key pressed, activating random mode");
                    random_mode = !random_mode;
                }
                _ => {}
            }
        }

        if random_mode {
            let actions = ["top", "bottom", "left", "right"];
            let mut rng = thread_rng();
            let random_index: usize = rng.gen_range(0..4);
            let random_action = actions[random_index];
            handle_key_event(&mut map, &texture_creator, &mut car_number, random_action);
        }

        move_cars(&mut map, &mut time_map, &mut velocity_map);
        update_car_speeds(&mut map);

        canvas.clear();
        canvas.copy(&texture, None, None).unwrap();

        for car in map.values_mut() {
            if car.speed == 5{
                car.distance += 5;
            }
            // display_duration(car);
            canvas
                .copy_ex(&car.texture, None, car.rect, car.angle, None, false, false)
                .unwrap();
        }

        canvas.present();

        ::std::thread::sleep(Duration::new(0, 1_000_000_000u32 / 60));
    }

    display_statistics(&mut canvas, &texture_creator, &ttf_context, &mut event_pump, &time_map, &velocity_map);
}


fn car_enters_intersection(car: &mut Car) {
    car.entry_intersection_time = GLOBAL_COUNTER.load(Ordering::SeqCst);
}


fn car_removed(car: &mut Car) {
    car.time_when_remove_from_canvas = GLOBAL_COUNTER.load(Ordering::SeqCst);
}


fn move_cars<'a>(map: &mut HashMap<String, Car<'a>>,time_map: &mut HashMap<u32, u32>,  velocity_map: &mut HashMap<u32, u32>) {
    let cars_to_move: Vec<String> = map
        .iter()
        .filter_map(|(key, car)| {
            let can_move = match car.from {
                "top" => map.values().all(|other_car| {
                    if other_car.from == "top"
                        && other_car.route == car.route
                        && other_car.id < car.id
                        && car.route != 3
                    {
                        (other_car.rect.y() as i32 - car.rect.y() as i32) > 100
                    } else {
                        true
                    }
                }),
                "bottom" => map.values().all(|other_car| {
                    if other_car.from == "bottom"
                        && other_car.route == car.route
                        && other_car.id < car.id
                        && car.route != 3
                    {
                        (car.rect.y() as i32 - other_car.rect.y() as i32) > 100
                    } else {
                        true
                    }
                }),
                "left" => map.values().all(|other_car| {
                    if other_car.from == "left"
                        && other_car.route == car.route
                        && other_car.id < car.id
                        && car.route != 3
                    {
                        (other_car.rect.x() as i32 - car.rect.x() as i32) > 180
                    } else {
                        true
                    }
                }),
                "right" => map.values().all(|other_car| {
                    if other_car.from == "right"
                        && other_car.route == car.route
                        && other_car.id < car.id
                        && car.route != 3
                    {
                        (car.rect.x() as i32 - other_car.rect.x() as i32) > 180
                    } else {
                        true
                    }
                }),
                _ => true,
            };

            if can_move {
                Some(key.clone())
            } else {
                None
            }
        })
        .collect();

    for key in cars_to_move {
        if let Some(car) = map.get_mut(&key) {
            match car.from {
                "top" => {
                    if car.route == 1 && car.rect.y() >= 289 && !car.turning {
                        car.turning = true;
                        car.angle = -90.0;
                    } else if car.route == 3 && car.rect.y() >= 225 && !car.turning {
                        car.turning = true;
                        car.angle = 90.0;
                    }

                    if car.turning {
                        car.rect.set_x(
                            car.rect.x() + car.speed * if car.angle == 90.0 { -1 } else { 1 },
                        );
                    } else {
                        car.rect.set_y(car.rect.y() + car.speed);
                    }
                }
                "bottom" => {
                    if car.route == 1 && car.rect.y() <= 269 && !car.turning {
                        car.turning = true;
                        car.angle = -90.0;
                    } else if car.route == 3 && car.rect.y() <= 338 && !car.turning {
                        car.turning = true;
                        car.angle = 90.0;
                    }

                    if car.turning {
                        car.rect.set_x(
                            car.rect.x() + car.speed * if car.angle == -90.0 { -1 } else { 1 },
                        );
                    } else {
                        car.rect.set_y(car.rect.y() - car.speed);
                    }
                }
                "left" => {
                    if car.route == 1 && car.rect.x() >= 396 && !car.turning {
                        car.turning = true;
                        car.angle = -90.0;
                    } else if car.route == 3 && car.rect.x() >= 305 && !car.turning {
                        car.turning = true;
                        car.angle = 90.0;
                    }

                    if car.turning {
                        car.rect.set_y(
                            car.rect.y() + car.speed * if car.angle == 90.0 { 1 } else { -1 },
                        );
                    } else {
                        car.rect.set_x(car.rect.x() + car.speed);
                    }
                }
                "right" => {
                    if car.route == 1 && car.rect.x() <= 365 && !car.turning {
                        car.turning = true;
                        car.angle = -90.0;
                    } else if car.route == 3 && car.rect.x() <= 455 && !car.turning {
                        car.turning = true;
                        car.angle = 90.0;
                    }

                    if car.turning {
                        car.rect.set_y(
                            car.rect.y() + car.speed * if car.angle == 90.0 { -1 } else { 1 },
                        );
                    } else {
                        car.rect.set_x(car.rect.x() - car.speed);
                    }
                }
                _ => {}
            }
        }
    }

    // Supprimer les voitures si elles sortent de l'écran
    map.retain(|_, car| {
        if car.rect.y() <= -40 || car.rect.y() >= 600 || car.rect.x() <= -40 || car.rect.x() >= 800 {
            car_removed(car); // Appelez la fonction car_removed
            if !time_map.contains_key(&car.id) {
                let passed_time = car.time_when_remove_from_canvas - car.entry_intersection_time;
                let velocity = car.distance / passed_time;
                println!("distance and time: {} {}", car.distance, passed_time);

                if !velocity_map.contains_key(&car.id) {
                    velocity_map.insert(car.id, velocity);
                }

                // Insérez passed_time dans time_map
                time_map.insert(car.id, passed_time);
            }
            false
        } else {
            true
        }
    });
}


//Mis a jour vitesse voiture
fn update_car_speeds(map: &mut HashMap<String, Car>) {
    let mut cars_in_intersection: Vec<&mut Car> = Vec::new();

    for (_, car) in map.iter_mut() {

        if is_in_intersection(car) && car.route != 3 {
            if !car.in_intersection {
                // car_enters_intersection(car);
                car.in_intersection = true;
            }
            cars_in_intersection.push(car);
        }
    }

    if cars_in_intersection.iter().all(|car| car.speed != 5) {
        cars_in_intersection.sort_by_key(|car| car.id);
        for (i, car) in cars_in_intersection.iter_mut().enumerate() {
            if i == 0 {
                car.speed = 5;
            } else {
                car.speed = 0;
            }
        }
    } else {
        for car in cars_in_intersection.iter_mut() {
            if car.speed == 5 {
                car.speed = 5;
            } else {
                car.speed = 0;
            }
        }
    }

    for car in map.values_mut() {
        if !is_in_intersection(car) && car.speed == 5 {
            car.speed = 3;
            car.in_intersection = false;
            car.passed_intersection = true;
            // car_removed(car);
        }else if car.route == 3 {
            if is_in_intersection(car) {
                car.speed = 5;
                car.in_intersection = true;
                // car_enters_intersection(car);
            } else if !is_in_intersection(car) && car.speed == 5 {
                car.speed = 3;
                car.passed_intersection = true;
                car.in_intersection = false;
                // car_removed(car);
            }
        }
    }
}


//Verifie si la voiture est dans l'intersection
fn is_in_intersection(c: &Car) -> bool {
    c.rect.y() >= 198 && c.rect.y() <= 369 && c.rect.x() >= 279 && c.rect.x() <= 481
}


fn display_statistics<'a>(
    canvas: &mut sdl2::render::Canvas<sdl2::video::Window>,
    texture_creator: &'a sdl2::render::TextureCreator<sdl2::video::WindowContext>,
    ttf_context: &'a sdl2::ttf::Sdl2TtfContext,
    event_pump: &mut sdl2::EventPump,
    time_map: &HashMap<u32, u32>,
    velocity_map: &HashMap<u32, u32>,
) {
    // Load statistics background texture
    let stats_texture = texture_creator
        .load_texture("src/assets/stats.png")
        .expect("Failed to load stats background image");

    // Clear the canvas and copy the stats background texture
    canvas.clear();
    canvas.copy(&stats_texture, None, None).unwrap();

    let font_size = 48; // Adjust font size as needed
    let font = ttf_context
        .load_font("src/assets/OpenSans-Bold.ttf", font_size)
        .expect("Failed to load font");

    // Compute statistics
    let vehicles_passed = time_map.values().count();
    let max_v = *velocity_map.values().max().unwrap_or(&0);
    let min_v = *velocity_map.values().min().unwrap_or(&0);
    let min_time = *time_map.values().min().unwrap_or(&0);
    let max_time = *time_map.values().max().unwrap_or(&0);
    // let close_calls = map.values().filter(|car| car.speed == 0).count();


    let stats = vec![
        format!("Vehicles Passed: {}", vehicles_passed),
        format!("Max Velocity: {}", max_v),
        format!("Min Velocity: {}", min_v),
        format!("Max Time: {}", max_time),
        format!("Min Time: {}", min_time),
        format!("Close Calls: {}", 0),
        format!("Collision: {}", 0),
    ];

    // Center text in window
    let window_size = canvas.output_size().unwrap();
    let text_height = font_size as u32 + 20; // Adjust spacing as needed
    let total_text_height = stats.len() as u32 * text_height;

    let mut y = (window_size.1 - total_text_height) / 2;
    for text in &stats {
        let surface = font
            .render(&text)
            .blended(Color::WHITE)
            .expect("Failed to create surface");
        let texture = texture_creator
            .create_texture_from_surface(&surface)
            .expect("Failed to create texture from surface");
        let TextureQuery { width, height, .. } = texture.query();
        let x = (window_size.0 - width) / 2;

        let target = Rect::new(x as i32, y as i32, width, height);
        canvas.copy(&texture, None, target).unwrap();

        y += height + 10; // Adjust spacing as needed
    }

    canvas.present();

    // Wait for user to close the statistics window
    loop {
        for event in event_pump.poll_iter() {
            if let Event::Quit { .. } = event {
                return;
            }
        }
    }
}


//Genere les voitures
fn generate_cars<'a>(
    side: &'a str,
    texture_creator: &'a TextureCreator<WindowContext>,
) -> (Texture<'a>, (Rect, usize)) {
    let mut rng = thread_rng();
    let random_route: i32 = rng.gen_range(1..=3);
    let random_car = rng.gen_range(1..=10);
    let src = format!("src/assets/{}/{}.png", side, random_car);
    let car_texture = texture_creator.load_texture(Path::new(&src)).unwrap();
    let (car_position, route) = car_route(side, random_route);

    (car_texture, (car_position, route))
}


//Determine la route a suivre pour la une voiture
fn car_route(side: &str, route: i32) -> (Rect, usize) {
    let init_down_pos = sdl2::rect::Rect::new(455, 560, 40, 40);
    let init_left_pos = sdl2::rect::Rect::new(0, 335, 40, 40);
    let init_right_pos = sdl2::rect::Rect::new(760, 225, 40, 40);
    let init_top_pos = sdl2::rect::Rect::new(305, 0, 40, 40);

    match side {
        "bottom" => match route {
            1 => (
                sdl2::rect::Rect::new(
                    init_down_pos.x - (init_down_pos.width() as i32 + 20),
                    init_down_pos.y,
                    40,
                    40,
                ),
                1,
            ),
            2 => (
                sdl2::rect::Rect::new(
                    init_down_pos.x - init_down_pos.width() as i32 + 10,
                    init_down_pos.y,
                    40,
                    40,
                ),
                2,
            ),
            _ => (init_down_pos, 3),
        },
        "right" => match route {
            1 => (
                sdl2::rect::Rect::new(
                    init_right_pos.x,
                    init_right_pos.y + (init_right_pos.height() as i32),
                    40,
                    40,
                ),
                1,
            ),
            2 => (
                sdl2::rect::Rect::new(
                    init_right_pos.x,
                    init_right_pos.y + (init_right_pos.height() as i32 - 20),
                    40,
                    40,
                ),
                2,
            ),
            _ => (init_right_pos, 3),
        },
        "top" => match route {
            1 => (
                sdl2::rect::Rect::new(
                    init_top_pos.x + (init_top_pos.width() as i32 + 20),
                    init_top_pos.y,
                    40,
                    40,
                ),
                1,
            ),
            2 => (
                sdl2::rect::Rect::new(
                    init_top_pos.x + (init_top_pos.width() as i32 - 10),
                    init_top_pos.y,
                    40,
                    40,
                ),
                2,
            ),
            _ => (init_top_pos, 3),
        },
        "left" => match route {
            1 => (
                sdl2::rect::Rect::new(
                    init_left_pos.x,
                    init_left_pos.y - (init_left_pos.height() as i32),
                    40,
                    40,
                ),
                1,
            ),
            2 => (
                sdl2::rect::Rect::new(
                    init_left_pos.x,
                    init_left_pos.y - (init_left_pos.height() as i32 - 20),
                    40,
                    40,
                ),
                2,
            ),
            _ => (init_left_pos, 3),
        },
        _ => panic!("Invalid side specified"),
    }
}
