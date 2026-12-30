//! The story, as a list of commands that `game` carries out one after another.

/// Who speaks.
#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Who {
    Nobody,
    Tori,
    Mongi,
    Moram,
    Songi,
    Pyogo,
    Neutari,
    Fox,
    Hana,
    Voice,
    Hush,
    Nuri,
    Memory,
    Radio,
    Deol,
    Kkong,
    Halbae,
    Sabak,
    Hoo,
    Jack,
    Letter,
    Onnuri,
    Nasa,
    Ttori,
    Noise,
    // The third part.
    Night,
    Spindle,
    Nod,
    Blink,
    Wink,
    Peep,
    Anvil,
    One,
    Two,
    Three,
    Four,
    Five,
    Six,
    Pup,
    Mole,
    Mountain,
    // The fourth.
    Sun,
    Tin,
    Eye,
    /// The small shade that was cold.
    Kkami,
}
pub type Talk = &'static [(Who, u32, &'static str)];
use Who::*;

pub fn name_of(who: Who) -> &'static str {
    match who {
        Nobody => "",
        Tori => "토리",
        Kkami => "깜이" /*= Kkami */,
        Mongi => "몽이",
        Moram => "촌장 모람",
        Songi => "송이",
        Pyogo => "표고",
        Neutari => "느타리",
        Fox => "여우 가면",
        Hana => "하나",
        Voice => "목소리",
        Hush => "???",
        Nuri => "누리",
        Memory => "기억",
        Radio => "무전",
        Deol => "차장 덜컹",
        Kkong => "꽁이",
        Halbae => "역장 하얀눈썹",
        Sabak => "사서 사박",
        Hoo => "후후",
        Jack => "잭 영감",
        Letter => "작은 유령",
        Onnuri => "온누리",
        Nasa => "나사 할머니",
        Ttori => "또리",
        Noise => "잡음",
        Night => "밤",
        Spindle => "물레",
        Nod => "소르르",
        Blink => "말똥이",
        Wink => "초롱이",
        Peep => "또랑이",
        Anvil => "모루",
        One => "첫째",
        Two => "둘째",
        Three => "셋째",
        Four => "넷째",
        Five => "다섯째",
        Six => "여섯째",
        Pup => "꼬마 수달",
        Mole => "두더지",
        Mountain => "산",
        Sun => "해님" /*= Sun */,
        Tin => "깡통 로봇" /*= Tin Can Robot */,
        Eye => "눈 아저씨" /*= Mister Eye */,
    }
}

// Expressions.
pub const CALM: u32 = 0;
pub const HAPPY: u32 = 1;
pub const HURT: u32 = 2;
pub const FIRM: u32 = 3;
pub const SAD: u32 = 4;
pub const STAR: u32 = 5;
pub const SLEEP: u32 = 6;
pub const GASP: u32 = 7;

/// What a scene plays by its own rules.
pub mod sp {
    pub const FALL: u32 = 1;
    pub const DREAM: u32 = 3;
    pub const RINGS: u32 = 4;
    pub const WHALE: u32 = 5;
    pub const MIRROR: u32 = 6;
    pub const SIMON: u32 = 7;
    pub const SIEGE: u32 = 8;
    pub const CLIMB: u32 = 9;
    pub const HEART: u32 = 10;
    pub const SEND: u32 = 11;
    pub const HOLD: u32 = 12;
    pub const ESCAPE: u32 = 13;
    pub const CHOICE: u32 = 14;
    pub const CREDITS: u32 = 15;
    pub const WAKE: u32 = 16;
    pub const TAG: u32 = 17;
    pub const NOTES: u32 = 18;
    pub const FLEE: u32 = 19;
    // The second part.
    pub const DASH: u32 = 20;
    pub const SIGNAL: u32 = 21;
    pub const COURSE: u32 = 22;
    pub const CARRY: u32 = 23;
    pub const GUARD: u32 = 24;
    pub const STORM: u32 = 25;
    pub const FLIP: u32 = 26;
    pub const WOODS: u32 = 28;
    pub const DANCE: u32 = 29;
    pub const EYE: u32 = 30;
    pub const LAMPS: u32 = 31;
    pub const RUSH: u32 = 32;
    pub const LIFT: u32 = 33;
    pub const STATIC: u32 = 34;
    pub const LETTERS: u32 = 35;
    pub const LINK: u32 = 36;
    pub const CHASE: u32 = 37;
    pub const ROLL: u32 = 38;
    pub const PICK: u32 = 39;
    // The third part.
    pub const METEOR: u32 = 40;
    pub const DRIFT: u32 = 41;
    pub const HERD: u32 = 42;
    pub const SNORE: u32 = 43;
    pub const FORGE: u32 = 44;
    pub const ERUPT: u32 = 45;
    pub const BIRDS: u32 = 47;
    pub const DRAW: u32 = 48;
    pub const SONG: u32 = 52;
    pub const LASTLIGHT: u32 = 53;
    pub const SIT: u32 = 54;
    pub const STARE: u32 = 55;
    pub const COUNT: u32 = 56;
    // The fourth part.
    pub const BEAM: u32 = 60;
    pub const SNOWBALL: u32 = 61;
    pub const MOON: u32 = 67;
    pub const THIEF: u32 = 68;
    pub const SEEK: u32 = 69;
    pub const BOARD: u32 = 70;
    pub const SLIDE: u32 = 71;
    pub const PRINTS: u32 = 72;
    pub const MAILTRAIN: u32 = 73;
    pub const WORM: u32 = 74;
    pub const PARASOL: u32 = 75;
    pub const CLAW: u32 = 76;
    pub const PAINT: u32 = 77;
    pub const POST: u32 = 78;
    pub const TOWER: u32 = 79;
    pub const BAKE: u32 = 80;
    pub const HOME: u32 = 81;
    pub const ORDER: u32 = 62;
    pub const PATROL: u32 = 63;
    pub const FLEDGE: u32 = 64;
    pub const DAWN: u32 = 65;
    pub const STAGE: u32 = 66;
}

/// Groups of things that appear together.
pub mod grp {
    pub const FIRST: u32 = 1;
    pub const HILL: u32 = 2;
    pub const LEDGE: u32 = 3;
    pub const POD: u32 = 4;
    pub const BEACON1: u32 = 5;
    pub const RING1: u32 = 6;
    pub const FOLK: u32 = 10;
    pub const KIDS: u32 = 11;
    pub const TOWN: u32 = 12;
    pub const BEACON2: u32 = 13;
    pub const MURAL: u32 = 14;
    pub const FOX_ROOF: u32 = 15;
    pub const MILLS: u32 = 20;
    pub const DRAFTS: u32 = 21;
    pub const RINGS: u32 = 22;
    pub const BEACON3: u32 = 23;
    pub const FOX_WIND: u32 = 24;
    pub const ESCAPE: u32 = 25;
    pub const SNEAK: u32 = 30;
    pub const PULSE: u32 = 31;
    pub const LAKE: u32 = 32;
    pub const MIRRORS: u32 = 33;
    pub const CHIMES: u32 = 34;
    pub const STATUES: u32 = 35;
    pub const BEACON4: u32 = 36;
    pub const FOX_HALL: u32 = 37;
    pub const SHADES2: u32 = 38;
    pub const SIEGE: u32 = 40;
    pub const ROAD: u32 = 50;
    pub const CLIMB: u32 = 51;
    pub const LETTERS: u32 = 60;
    pub const PARTY: u32 = 61;
    pub const KEYS: u32 = 41;
    pub const KEY_SHADES: u32 = 42;
    pub const TRAPPED: u32 = 43;
    pub const TRAP_SHADES: u32 = 44;
    pub const NOTES: u32 = 45;
    pub const FLEE: u32 = 46;
    pub const REST: u32 = 47;
    pub const DELIVER: u32 = 48;
    pub const ROOM: u32 = 49;
    pub const FAREWELL: u32 = 52;
    pub const GEARS: u32 = 53;
    pub const MILL1: u32 = 70;
    pub const MILL2: u32 = 71;
    pub const MILL3: u32 = 72;
    pub const DRAFT1: u32 = 73;
    pub const DRAFT2: u32 = 74;
    pub const DRAFT3: u32 = 75;
}

pub enum C {
    /// A line that waits for the player.
    Say(Who, u32, &'static str),
    /// A line that plays while the player moves.
    Shout(Who, u32, &'static str, f32),
    Goal(&'static str),
    /// How to do it, until the goal is met.
    Keys(&'static str),
    /// Until the player is this close to a place.
    Go(f32, f32, f32),
    /// Until this many more seeds are picked up.
    Seeds(u32),
    /// Until this many things of a group are done.
    Need(u32, u32),
    Wait(f32),
    Lock,
    Free,
    /// Camera place, what it looks at, and how long it takes to get there.
    Cam([f32; 3], [f32; 3], f32),
    /// Keep the camera on the robot, from an angle and a distance.
    Face(f32, f32, f32),
    Mood(u32, f32),
    Music(u32),
    Sound(u32),
    Dark(f32),
    Bright(f32),
    White(f32),
    Show(u32),
    Hide(u32),
    /// 1 glide, 2 pulse, 4 dimming.
    Give(u32),
    /// The Hush rises to a height at a speed.
    Rise(f32, f32, f32),
    /// It comes as a wall: direction, where it starts, speed.
    Wall([f32; 2], f32, f32),
    Calm(f32),
    Check(f32, f32),
    Place(f32, f32, f32),
    /// Puts the robot there for a talk, and leaves everything else as it is.
    Stand(f32, f32, f32),
    Title(&'static str, &'static str),
    Play(u32),
    /// Color spreads from a place.
    Color(f32, f32, f32),
    Drain(f32),
    Shake(f32),
    Toast(&'static str),
    Friend(u32),
    /// The small shade: 0 not here, 1 cold, 2 warm and close behind, 3 at the lamps. And where, or 0 for beside the robot.
    Pal(u32, f32, f32),
    /// How many walk behind the robot.
    Crew(u32),
    /// Where the girl stands, and whether she wears her mask.
    Girl(f32, f32, f32, f32, u32),
    GirlGone,
    Save(u32),
    End,

    // ---- The second part, whose things stand where the script says.
    /// Waits for another world.
    Realm(u32),
    /// Things of a kind and look: group, kind, look, lit, and places as x, height above the ground, z.
    Put(u32, u32, u32, u32, &'static [[f32; 3]]),
    /// Shades that walk between two places.
    Shades(u32, &'static [[f32; 4]]),
    /// Somebody who talks when asked: group, who, x, z, yaw.
    Npc(u32, Who, f32, f32, f32, Talk),
    /// Something to look at: group, look, x, z, yaw, what one does with it.
    Spot(u32, u32, f32, f32, f32, &'static str, Talk),
    /// Rising air or water: x, y, z, radius, top.
    Drafts(u32, &'static [[f32; 5]]),
    /// Water, cold, and wind along x and z.
    Air(u32, f32, f32, f32),
    /// A scene with places of its own.
    Run(u32, &'static [[f32; 4]]),
    /// Asks. The number is the right answer, 0 or 1, and the lines follow the other one.
    Pick(&'static str, &'static str, u32, Talk),
    /// The train at a place, its heading and its speed.
    Train(f32, f32, f32, f32, f32),
    TrainGone,
    /// The little one: 0 away, 1 follows, 2 waits at a place.
    Little(u32, f32, f32, f32, u32),
    /// How strong the noise is, and where it comes from.
    Static(f32, f32, f32, f32),
    /// The robot forgets its own name, or knows it again.
    Nameless(u32),
    /// Turns what is lit in a group on or off.
    Light(u32, u32),
    Flash,
    /// Opens the way or closes it: solids with this tag.
    Open(u32, u32),
    /// Calls that come while something else goes on: when, who, look, line, seconds.
    Tell(&'static [(f32, Who, u32, &'static str, f32)]),
    /// A whale: 1 the young one, 2 its mother; x, y, z, yaw.
    Whale(u32, f32, f32, f32, f32),
    WhaleGone,
    /// Puts the robot at an exact height.
    Perch(f32, f32, f32, f32),

    // ---- The third part.
    /// Goes on with another chapter.
    Jump(u32),
    /// As `Cam`, with heights above the ground.
    Shot([f32; 3], [f32; 3], f32),
    /// The eyes of the Night in the sky: 0 none, 1 awake, 2 half closed, 3 asleep; place and size.
    Giant(u32, f32, f32, f32, f32),
    /// Whether shades and what hunts can be seen in mirrors only.
    Unseen(u32),
    /// How bright the lighthouse is, and the one beyond the stars.
    Tower(f32),
    Tower2(f32),
    /// Which of the robots have put out their lights, as bits: the first is 1, the hero 64, the little one 128.
    Lights(u32),
    /// 1 confetti, 2 fireworks.
    Fest(u32),
    /// A photograph.
    Snap,
    /// How much of the sun the Night covers.
    Moon(f32),

    // ---- How it is filmed.
    /// An effect of `vfx::fx`: which, x, height above the ground (or above 1000 the height itself), z, size.
    Fx(u32, f32, f32, f32, f32),
    /// How much closer the picture is, how far it leans, and how fast it gets there. Until the player moves again.
    Lens(f32, f32, f32),
    /// Time goes slower: how much, and for how long.
    Slow(f32, f32),
}
use C::*;

/// The command at which each chapter starts is the one after its `Save`.
pub static SCRIPT: &[C] = &[
    Save(0),
    Lock,
    Mood(9, 0.0),
    Music(1),
    Dark(0.0),
    Friend(0),
    Play(sp::FALL),

    // ------------------------------------------------------------ 1. The meadow
    Save(1),
    Lock,
    Mood(0, 0.0),
    Friend(0),
    Place(0.0, -36.0, 0.4),
    Check(0.0, -36.0),
    Music(2),
    Play(sp::WAKE),
    Bright(1.6),
    Wait(1.2),
    Friend(1),
    Face(0.5, 3.4, 0.2),
    Say(Mongi, 0, "하늘에서 도토리가 떨어졌다!!" /*= An acorn just fell out of the sky!! */),
    Say(Tori, CALM, "……도토리 아니에요. 배달 로봇 토리예요." /*= ...I'm not an acorn. I'm Tori. A delivery robot. */),
    Say(Mongi, 0, "말하는 도토리다! 난 몽이! 넌 어디서 왔어?" /*= It talks! I'm Mongi! Where are you from? */),
    Say(Tori, SAD, "……모르겠어요. 머릿속이 텅 비어 있어요. 가방에 편지 한 통만 있어요." /*= ...I don't know. My head is empty. All I have is one letter in my bag. */),
    Sound(9),
    Say(Tori, CALM, "'하늘등대, 하나에게.'" /*= "To Hana, at the Sky Lighthouse." */),
    Say(Mongi, 0, "하늘등대? 거긴 아무도 안 살아! 며칠 전엔 등대 별까지 꺼졌다고." /*= The Sky Lighthouse? Nobody lives there! A few days ago even its star went out. */),
    Say(Tori, GASP, "몽이. 이 글씨…… 제 글씨예요." /*= Mongi. This handwriting... is mine. */),
    Say(Mongi, 0, "네가 썼는데, 네가 기억을 못 해?" /*= You wrote it, and you don't remember? */),
    Say(Tori, FIRM, "네. 그러니까 가야 해요. 하나라는 사람을 만나면, 알 수 있을 거예요." /*= No. So I have to go. If I find this Hana, I'll find out. */),
    Title("1장", "하늘에서 떨어진 도토리"),
    Free,
    Goal("몽이를 따라가기"),
    Keys("move"),
    Go(-2.0, -27.0, 4.0),
    Shout(Mongi, 0, "통나무는 폴짝! 넘어 봐.", 4.0),
    Keys("jump"),
    Go(-9.0, -17.0, 4.0),
    Shout(Mongi, 0, "잘한다! 반짝이는 건 별씨앗이야. 주우면 불이 환해져.", 5.0),
    Go(-4.0, -7.5, 4.0),
    Show(grp::FIRST),
    Go(5.0, 0.0, 4.5),
    Shout(Mongi, 0, "이 등불, 며칠째 꺼져 있어. 네 머리 위 불을 조금 나눠 줘 봐!" /*= This lantern's been out for days. Try sharing a little of the light on your head! */, 4.5),
    Goal("등불에 불 나눠 주기"),
    Keys("use"),
    Need(grp::FIRST, 1),
    Wait(0.8),
    Say(Tori, STAR, "어…? 나눠 줬는데, 제 불이 줄지 않았어요."),
    Say(Mongi, 0, "당연하지. 빛은 나눠도 줄지 않아. 우리 할머니가 늘 그랬어."),
    Free,
    Show(grp::HILL),
    Goal("언덕의 등불 밝히기"),
    Keys("look"),
    Need(grp::HILL, 2),
    Wait(0.6),
    Say(Tori, GASP, "몽이. 저기 이끼 낀 석상… 저랑 닮았어요."),
    Say(Mongi, 0, "어? 진짜네! 가슴에 'T-0'이라고 쓰여 있는데, 뒤는 지워졌어." /*= Huh? You're right! It says 'T-0' on its chest, but the rest has worn off. */),
    Shout(Mongi, 0, "그보다 저 서쪽 바위 위! '바람잎'이 자랐어. 모자에 달면 날 수 있을걸?" /*= Never mind that, look up on that rock in the west! A windleaf! Put it on your cap and you might fly! */, 5.0),
    Free,
    Show(grp::LEDGE),
    Goal("바위 위의 바람잎 얻기"),
    Keys("spring"),
    Need(grp::LEDGE, 1),
    Give(1),
    Sound(9),
    Lock,
    Music(7),
    Face(0.6, 3.2, 0.1),
    Say(Tori, STAR, "돌아가요! 모자가 돌아가요!"),
    Say(Mongi, 0, "점프를 꾹 누르고 있어 봐! 바람길로 날아가자! 따라와!" /*= Hold Jump and keep holding it! Come on, down the road of the wind! Follow me! */),
    Free,
    Drafts(90, &[[-21.0, 0.0, 17.0, 4.0, 25.0]]),
    Goal("바람을 타고 고리 여섯 개 지나기" /*= Ride the wind through six rings */),
    Keys("draft"),
    Run(sp::COURSE, &[[-21.0, 20.0, 17.0, 0.0], [-4.0, 16.4, 10.0, 0.0], [12.0, 12.8, 4.0, 0.0], [22.0, 9.6, -10.0, 0.0], [14.0, 6.2, -24.0, 0.0], [0.0, 3.2, -33.0, 0.0]]),
    Hide(90),
    Show(grp::POD),
    Shout(Mongi, 0, "야호! 너 진짜 처음 나는 거 맞아? ……어, 저기 네가 떨어진 자리. 뭔가 반짝여!" /*= Woohoo! Is this really your first flight? ...Hey, that's where you fell. Something's shining! */, 5.0),
    Goal("떨어진 자리에서 반짝이는 것 보기" /*= See what is shining where you fell */),
    Keys("glide"),
    Need(grp::POD, 1),
    Lock,
    Face(-0.4, 3.0, 0.1),
    Say(Tori, CALM, "제 이름표예요. 'T-07'." /*= My name plate. "T-07". */),
    Say(Mongi, 0, "……T-07? 아까 그 석상이 'T-0'이었잖아. 그럼 저건…… 네 가족이야?" /*= ...T-07? The statue said 'T-0'. Then that thing... is your family? */),
    Music(0),
    Wait(1.2),
    Say(Mongi, 0, "……토리. 새소리가, 뚝 그쳤어." /*= ...Tori. The birds. They just stopped. */),
    Mood(5, 4.0),
    Shake(0.5),
    Sound(10),
    Cam([4.0, 9.0, -24.0], [0.0, -8.0, -80.0], 2.0),
    Rise(-9.0, 4.0, 0.05),
    Wait(2.2),
    Say(Hush, 0, "……토…리……"),
    Say(Tori, GASP, "방금, 제 이름을…"),
    Say(Mongi, 0, "고요다!! 색도 소리도 다 삼켜 버려! 뛰어! 언덕 위 봉화까지!!"),
    Free,
    Check(0.0, -30.0),
    Wall([0.0, 1.0], -56.0, 5.3),
    Music(3),
    Goal("언덕 위 봉화로 도망치기"),
    Keys("run"),
    Show(grp::BEACON1),
    Tell(&[(1.0, Mongi, 0, "안개에 잡히면 불이 꺼져! 등불 옆은 안전해!", 4.0), (6.0, Hush, 7, "같이…… 있자……" /*= Stay... with me... */, 3.0), (10.0, Mongi, 0, "돌아보지 마!! 다 왔어!!" /*= Don't look back!! Almost there!! */, 3.5)]),
    Go(0.0, 28.0, 7.0),
    Goal("봉화에 불 붙이기"),
    Keys("use"),
    Need(grp::BEACON1, 1),
    Check(0.0, 29.0),
    Show(grp::RING1),
    Goal("봉화가 타오를 때까지 작은 등불 지키기"),
    Shout(Mongi, 0, "봉화가 커질 때까지 버텨야 해! 꺼진 등불을 다시 켜 줘!", 5.0),
    Play(sp::HOLD),
    Calm(1.2),
    Lock,
    Sound(11),
    Music(4),
    Cam([14.0, 14.0, 18.0], [0.0, 14.0, 38.0], 1.6),
    Color(0.0, 34.0, 90.0),
    Mood(2, 5.0),
    Wait(4.5),
    Cam([-3.0, 13.0, 28.0], [0.0, 36.0, 300.0], 3.0),
    Wait(2.8),
    Sound(12),
    Say(Tori, GASP, "등대가… 방금 깜빡였어요. 대답하는 것처럼."),
    Say(Mongi, 0, "말도 안 돼. 저 등대, 육백 년 동안 아무한테도 대답한 적 없어!" /*= No way. That lighthouse has never answered anybody. Not in six hundred years! */),
    Say(Mongi, 0, "토리. 너…… 대체 누구야?" /*= Tori. Who... are you? */),

    // ------------------------------------------------------------ 2. The village
    Save(2),
    Friend(1),
    Give(1),
    Free,
    Mood(1, 6.0),
    Music(5),
    Goal("바람을 타고 버섯마을로 건너가기"),
    Keys("glide"),
    Go(-2.0, 93.0, 6.0),
    Check(-2.0, 93.0),
    Title("2장", "색을 잃은 마을"),
    Drain(0.24),
    Show(grp::FOLK),
    Shout(Mongi, 0, "마을 색이… 다 빠졌어. 고요가 다녀간 거야.", 5.0),
    Goal("촌장 모람 만나기"),
    Go(0.0, 120.0, 4.5),
    Lock,
    Cam([5.6, 5.6, 115.0], [0.0, 3.6, 124.0], 1.4),
    Say(Moram, 0, "오오, 손님인가. 처음 보는 얼굴인데…"),
    Say(Moram, 0, "이상하게 반갑구먼. 허허, 왜 눈물이 나려 하지."),
    Say(Moram, 0, "……인사는 나중에 하세. 아이 셋이 숨바꼭질을 하다 안 돌아왔네. 곧 밤이야. 고요가 오기 전에 찾아 주게!" /*= ...Greetings can wait. Three children went to play hide-and-seek and never came back. Night is near. Find them before the Hush does! */),
    Free,
    Show(grp::KIDS),
    Goal("숨은 아이들 찾기"),
    Keys("listen"),
    Mood(2, 45.0),
    Need(grp::KIDS, 3),
    Wait(0.5),
    Say(Pyogo, 0, "근데 그냥은 안 가! 나 잡으면 갈게! 메롱!"),
    Goal("도망치는 표고 잡기"),
    Keys("run"),
    Play(sp::TAG),
    Say(Pyogo, 0, "헉, 헉… 다리도 짧은 게 왜 이렇게 빨라!"),
    Say(Tori, HAPPY, "배달 로봇이니까요."),
    Goal("촌장에게 돌아가기"),
    Go(0.0, 121.0, 5.0),
    Lock,
    Music(0),
    Cam([-5.6, 5.6, 115.6], [0.0, 3.4, 124.0], 1.4),
    Say(Songi, 0, "할아버지, 얘 벽화에 있는 애야! 동글동글하고 머리에 별 달린 애!"),
    Mood(5, 3.0),
    Shake(0.7),
    Sound(10),
    Wait(1.4),
    Say(Pyogo, 0, "드, 등불이…… 다 꺼졌어!" /*= Th-the lanterns... They all went out! */),
    Say(Moram, 0, "벌써 왔는가! 작은 불로는 안 되네. 창고를 열게! 보름등을 꺼내!" /*= Here already! A small light won't do. Open the shed! Bring out the Moon Lantern! */),
    Say(Mongi, 0, "보름등? 축제 때 굴리는, 그 집채만 한 거?!" /*= The Moon Lantern? That giant thing you roll at the festival?! */),
    Say(Tori, FIRM, "굴려요! 제가 밀게요!" /*= Let's roll it! I'll push! */),
    Free,
    Hide(grp::FOLK),
    Hide(grp::KIDS),
    Music(3),
    Show(grp::TOWN),
    Goal("보름등을 굴려 마을 등불 다섯 개 되살리기" /*= Roll the Moon Lantern and bring five lanterns back to life */),
    Keys("moon"),
    Tell(&[(3.0, Mongi, 0, "그림자가 온다! 그냥 밀어 버려!!" /*= Shadows! Just roll right over them!! */, 4.0), (16.0, Songi, 0, "이쪽! 이쪽 등불도!" /*= Over here! This lantern, too! */, 3.5), (30.0, Hush, 7, "불…… 켜지…… 마……" /*= No... more... lights... */, 3.5), (44.0, Pyogo, 0, "토리 힘내라! 도토리 힘내라!" /*= Go, Tori! Go, acorn! */, 3.5)]),
    Run(sp::MOON, &[[2.0, 126.0, 0.0, 0.0]]),
    Show(grp::BEACON2),
    Show(grp::FOLK),
    Lock,
    Sound(11),
    Music(6),
    Cam([19.0, 13.0, 121.0], [0.0, 6.0, 142.0], 1.2),
    Color(0.0, 140.0, 88.0),
    Mood(3, 5.0),
    Fest(3),
    Wait(4.5),
    Say(Songi, 0, "색이다! 색이 돌아왔어!"),
    Say(Pyogo, 0, "토리 최고! 도토리 만세!"),
    Say(Tori, HAPPY, "도토리 아니… 아니에요. 오늘은 도토리 할게요."),
    Free,
    Show(grp::MURAL),
    Goal("마을 서쪽의 벽화 보러 가기"),
    Keys(""),
    Need(grp::MURAL, 1),
    Lock,
    Cam([-22.6, 5.6, 154.6], [-31.0, 4.4, 157.0], 1.0),
    Say(Moram, 0, "수백 년을 이어 그린 그림일세. 등대 꼭대기에 앉은 둥근 별. 그게 별지기야." /*= We've been adding to this painting for hundreds of years. The round star on top of the lighthouse: that is a Starkeeper. */),
    Say(Moram, 0, "등대 별이 꺼질 때마다 하늘에서 내려와, 봉화 넷을 켜고, 등대에 올라 별이 되었지. 여섯이나." /*= Whenever the star went out, one came down from the sky, lit the four beacons, climbed the lighthouse and became a star. Six of them so far. */),
    Say(Tori, CALM, "그 여섯은, 지금 어디 있어요?" /*= Where are those six now? */),
    Say(Moram, 0, "……아무도 돌아오지 않았네." /*= ...Not one of them came back. */),
    Fest(0),
    Free,
    Show(grp::REST),
    Shout(Songi, 0, "토리! 느타리가 없어! 북쪽 절벽에 갔나 봐!" /*= Tori! Oyster is gone! Probably up at the north cliff! */, 4.5),
    Goal("북쪽 절벽에서 느타리 찾기"),
    Go(-3.0, 190.0, 4.0),
    Lock,
    Cam([-6.5, 7.4, 183.0], [0.0, 9.0, 196.0], 1.4),
    Say(Neutari, 0, "……토리. 여기선 들려. 등대 쪽에서 누가 우는 소리."),
    Say(Tori, CALM, "저도 들려요. 화난 소리가 아니네요. …외로운 소리예요."),
    Say(Neutari, 0, "할아버지는 그게 고요래. 다들 무서워해. 근데 난, 우는 사람한테서 도망치는 건 좀 이상해." /*= Grandpa says that's the Hush. Everyone's scared of it. But running away from somebody who's crying seems a little strange to me. */),
    Say(Neutari, 0, "하늘도 졸린가 봐. 방금 하품 소리 났어." /*= I think the sky's sleepy, too. I just heard it yawn. */),
    Dark(1.4),
    Wait(1.6),
    Music(1),
    Play(sp::DREAM),
    Dark(0.2),
    Place(-14.0, 160.0, 2.6),
    Check(-14.0, 160.0),
    Mood(3, 0.0),
    Show(grp::FOX_ROOF),
    Music(0),
    Bright(1.4),
    Face(0.3, 3.6, 0.15),
    Say(Tori, GASP, "……꿈. 다섯 음짜리 노래. 누구 목소리였지?"),
    Girl(-14.0, 168.0, 6.2, 3.5, 1),
    Cam([-12.0, 5.2, 157.0], [-14.0, 9.2, 168.0], 1.6),
    Say(Fox, 0, "일곱 번째구나."),
    Say(Tori, GASP, "누구세요? 일곱 번째라뇨?"),
    Say(Fox, 0, "……이번엔 노래까지 기억하네."),
    Say(Fox, 0, "부탁이야. 등대에 오르지 마."),
    GirlGone,
    Sound(13),
    Wait(1.4),
    Say(Tori, SAD, "편지를 전해야 하는데. 왜 그렇게 슬픈 목소리였을까요."),

    // ------------------------------------------------------------ 3. The wind
    Save(3),
    Friend(1),
    Give(1),
    Free,
    Place(-40.0, 144.0, -1.5),
    Check(-40.0, 144.0),
    Color(0.0, 34.0, 90.0),
    Color(0.0, 140.0, 88.0),
    Mood(6, 0.0),
    Music(7),
    Bright(1.2),
    Show(grp::FOLK),
    Title("3장", "멈춰 버린 바람"),
    Say(Mongi, 0, "잘 잤어? 바람 협곡은 이쪽이야. 근데 풍차가 다 멈췄대."),
    Say(Mongi, 0, "풍차에 불을 나눠 주면 바람이 다시 솟을 거야. 그 바람을 타고 꼭대기까지!"),
    Goal("바람 협곡으로 건너가기"),
    Show(grp::MILL1),
    Go(-82.0, 150.0, 8.0),
    Check(-82.0, 150.0),
    Goal("첫 번째 풍차 돌리기"),
    Keys("use"),
    Need(grp::MILL1, 1),
    Show(grp::DRAFT1),
    Check(-118.0, 168.0),
    Shout(Mongi, 0, "바람이 솟는다! 뛰어들어서 바람잎을 펴!", 5.0),
    Goal("상승기류를 타고 두 번째 풍차로"),
    Keys("draft"),
    Go(-158.0, 160.0, 9.0),
    Check(-156.0, 160.0),
    Say(Tori, GASP, "이 풍차 톱니…… 제 무릎에 들어 있는 거랑 똑같아요. 나사 구멍까지요." /*= The cogs in this mill... are just like the ones in my knees. Down to the screw holes. */),
    Say(Mongi, 0, "에이, 설마~ 넌 저 하늘 너머에서 왔잖아." /*= Come on~ You came from beyond the sky. */),
    Free,
    Show(grp::MILL2),
    Goal("두 번째 풍차에 불 나눠 주기" /*= Share your light with the second mill */),
    Keys("use"),
    Need(grp::MILL2, 1),
    Show(grp::DRAFT2),
    Check(-160.0, 158.0),
    Shout(Tori, HAPPY, "구름이 저 아래에 있어요!", 4.0),
    Show(grp::MILL3),
    Goal("세 번째 풍차로"),
    Need(grp::MILL3, 1),
    Check(-168.0, 205.0),
    Lock,
    Show(grp::DRAFT3),
    Show(grp::RINGS),
    Cam([-176.0, 52.0, 196.0], [-130.0, 52.0, 208.0], 1.6),
    Say(Mongi, 0, "바람길이 보여! 빛나는 고리를 차례로 지나면 봉화까지 날아갈 수 있어."),
    Free,
    Goal("바람 고리를 지나 봉화섬에 내리기"),
    Keys("draft"),
    Play(sp::RINGS),
    Check(-124.0, 222.0),
    Show(grp::BEACON3),
    Goal("바람의 봉화 밝히기"),
    Keys("use"),
    Need(grp::BEACON3, 1),
    Lock,
    Sound(11),
    Cam([-112.0, 60.0, 212.0], [-130.0, 58.0, 229.0], 1.2),
    Color(-128.0, 226.0, 95.0),
    Mood(2, 6.0),
    Wait(4.0),
    Say(Mongi, 0, "와… 노을이다. 어? 토리, 저기! 공중에 노랫소리가 떠다녀!"),
    Say(Tori, STAR, "소리가 보여요. 잡을 수 있을까요?"),
    Free,
    Show(grp::NOTES),
    Goal("떠다니는 노랫소리 다섯 개 잡기"),
    Keys("draft"),
    Play(sp::NOTES),
    Check(-124.0, 222.0),
    Lock,
    Face(2.4, 4.6, 0.14),
    Say(Nuri, 0, "우우우우———"),
    Say(Mongi, 0, "대, 대답했어! 하늘고래 누리야! 전설인 줄만 알았는데!"),
    Say(Tori, CALM, "'기다릴게'라고 한 것 같아요."),
    Say(Mongi, 0, "고래 말도 알아들어?"),
    Say(Tori, GASP, "……어? 왜 알아들었지?"),
    Music(0),
    Stand(-124.2, 221.6, 2.43),
    Girl(-122.0, 219.0, 0.0, -0.71, 1),
    Cam([-119.0, 54.5, 223.4], [-123.3, 53.4, 220.4], 0.0),
    Say(Fox, 0, "세 번째 봉화까지 켰네. 앞의 여섯도 전부 너처럼 웃었어." /*= Three beacons already. The six before you smiled just like that. */),
    Say(Tori, CALM, "앞의 여섯이요? 별지기 말인가요?"),
    Say(Fox, 0, "그 애들이 별이 됐다고 믿어? 정말로?"),
    Say(Tori, SAD, "……무슨 뜻이에요?"),
    Say(Fox, 0, "편지는 버려. 도망쳐. 고요가 널 찾기 전에."),
    Sound(10),
    Shake(1.0),
    GirlGone,
    Mood(5, 4.0),
    Rise(26.0, 2.2, 0.09),
    Music(3),
    Say(Hush, 0, "토리…… 왜…… 안…… 와……"),
    Say(Mongi, 0, "아래에서 올라온다! 섬이 무너져! 동쪽으로 뛰어내려!!"),
    Free,
    Show(grp::ESCAPE),
    Goal("동쪽 절벽에서 뛰어내려 바람 타기"),
    Keys("glide"),
    Play(sp::ESCAPE),
    Music(8),
    Mood(2, 6.0),
    Calm(0.6),
    Goal("하늘고래 누리의 등에서 버티기"),
    Keys("whale"),
    Play(sp::WHALE),

    // ------------------------------------------------------------ 4. The ruins
    Save(4),
    Friend(1),
    Give(1),
    Lock,
    Place(150.0, 110.0, 0.2),
    Check(150.0, 110.0),
    Color(0.0, 34.0, 90.0),
    Color(0.0, 140.0, 88.0),
    Color(-128.0, 226.0, 95.0),
    Mood(4, 0.0),
    Music(9),
    Bright(1.4),
    Title("4장", "해가 뜨지 않는 유적"),
    Face(0.4, 3.8, 0.15),
    Say(Nuri, 0, "우우우—……"),
    Say(Tori, CALM, "누리가 그러는데요, 여긴 고요의 그림자가 돌아다닌대요. '그늘'이요. 빛을 보면 쫓아온대요." /*= Nuri says the Hush has shadows, and they wander around here. Shades. They come after any light they see. */),
    Say(Mongi, 0, "고래 말은 네가 통역해라…… 그래서, 마지막 봉화는 이 유적 안쪽이지?" /*= You're in charge of whale... So the last beacon is deep inside these ruins, right? */),
    Say(Mongi, 0, "그럼 불을 낮추고, 살금살금 가자." /*= Then turn yours down low, and let's tiptoe. */),
    Give(4),
    Free,
    Show(grp::SNEAK),
    Goal("그늘을 피해 돌문까지 가기"),
    Keys("dim"),
    Go(134.0, 143.0, 4.5),
    Check(134.0, 144.0),
    Shout(Mongi, 0, "휴우… 심장 떨어질 뻔했어. 난 심장 없지만.", 4.5),
    Show(grp::PULSE),
    Goal("호수 한가운데의 빛 살펴보기"),
    Keys(""),
    Need(grp::PULSE, 1),
    Give(2),
    Sound(9),
    Lock,
    Face(0.5, 3.2, 0.1),
    Say(Tori, STAR, "불이… 파도처럼 퍼져요."),
    Say(Memory, 0, "\u{201c}무서울 땐 크게 숨을 쉬고, 불을 확 펼쳐. 그늘은 빛에 안기면 사라져.\u{201d}"),
    Say(Tori, CALM, "또 그 목소리예요. 이걸… 누가 저한테 가르쳐 줬어요."),
    Free,
    Show(grp::LAKE),
    Goal("빛 파동으로 그늘 쫓아내기"),
    Keys("pulse"),
    Need(grp::LAKE, 4),
    Check(160.0, 165.0),
    Show(grp::MIRRORS),
    Goal("거울을 돌려 빛을 수정까지 잇기"),
    Keys("mirror"),
    Play(sp::MIRROR),
    Check(183.0, 188.0),
    Sound(12),
    Lock,
    Cam([170.0, 9.0, 190.0], [160.0, 2.0, 206.0], 1.4),
    Say(Mongi, 0, "유적 문에 빛이 들어왔어! 근데 홈이 세 개 비어 있네."),
    Pal(1, 156.0, 200.0),
    Cam([155.0, 2.7, 196.6], [156.1, 2.1, 200.0], 1.2),
    Say(Kkami, 0, "……반짝반짝. 깜깜한 데 있어서…… 따뜻해……" /*= ...Shiny, shiny. It's dark... and these are warm... */),
    Say(Tori, GASP, "문 앞에 누가 있어요! 조각을 꼭 껴안고 있는데…… 작은 그늘이에요!" /*= Someone's by the door! It's hugging the pieces... It's a little shade! */),
    Say(Mongi, 0, "앗, 도망간다! 거기 서, 빛 도둑!" /*= Hey, it's running! Stop, light thief! */),
    Free,
    Music(3),
    Goal("달아나는 꼬마 그늘 붙잡기" /*= Catch the runaway little shade */),
    Keys("thief"),
    Play(sp::THIEF),
    Lock,
    Dark(0.35),
    Music(9),
    Stand(199.4, 182.4, 1.02),
    Pal(1, 201.7, 183.8),
    Cam([203.0, 2.5, 179.7], [200.6, 1.72, 183.1], 0.0),
    Bright(0.5),
    Say(Kkami, 0, "추워…… 이거 안고 있으면…… 덜 추워……" /*= Cold... When I hold this... it's less cold... */),
    Say(Tori, SAD, "……추웠구나. 그래서 가져갔구나." /*= ...You were cold. That's why you took them. */),
    Say(Mongi, 0, "잠깐. 그늘은 빛을 먹으러 오는 게 아니라…… 추워서 모여드는 거였어?" /*= Wait. Shades don't come to eat the light... They gather because they're cold? */),
    Free,
    Spot(90, 0, 200.0, 190.0, 0.0, "불 나눠 주기" /*= Share your light */, &[]),
    Goal("꼬마 그늘에게 불 나눠 주기" /*= Share your light with the little shade */),
    Keys("use"),
    Need(90, 1),
    Hide(90),
    Lock,
    Goal(""),
    Keys(""),
    Stand(199.4, 182.4, 1.02),
    Cam([203.0, 2.5, 179.7], [200.6, 1.72, 183.1], 0.7),
    Pal(2, 0.0, 0.0),
    Music(1),
    Wait(1.4),
    Say(Kkami, 0, "……어? ……안 추워. 안 추워!" /*= ...Huh? ...Not cold. Not cold! */),
    Say(Mongi, 0, "웃었다! 까만 애니까…… 깜이! 네 이름은 깜이야!" /*= It smiled! You're so dark, let's see... Kkami! Your name is Kkami! */),
    Say(Kkami, 0, "깜…이? 깜이! ……이거, 돌려줄게." /*= Kka...mi? Kkami! ...Here, you can have these back. */),
    Sound(9),
    Say(Tori, CALM, "조각에 글씨가 있어요. 누가 쓴 일기예요." /*= There's writing on the pieces. It's someone's diary. */),
    Say(Memory, 0, "\u{201c}토리가 물었다. '하나, 앞의 여섯은 어디 갔어요?' 나는 대답하지 못했다.\u{201d}"),
    Say(Memory, 0, "\u{201c}등대는 별을 하나만 태운다. 내가 그렇게 만들었다. 내가 잘못 만들었다.\u{201d}"),
    Say(Tori, SAD, "……제 이름이 있어요. 가요. 끝까지 알아야겠어요." /*= ...It has my name in it. Let's go. I need to know the rest. */),
    Free,
    Show(grp::CHIMES),
    Goal("노래하는 수정 앞으로 가기"),
    Keys(""),
    Go(160.0, 194.0, 4.0),
    Check(160.0, 193.0),
    Goal("수정의 노래를 따라 연주하기"),
    Keys("simon"),
    Play(sp::SIMON),
    Lock,
    Sound(11),
    Say(Mongi, 0, "열렸다! 근데 토리, 그 노래를 어떻게 알았어?"),
    Say(Tori, SAD, "꿈에서요. …꿈이 아니었나 봐요."),
    Free,
    Show(grp::BEACON4),
    Goal("유적의 봉화 밝히기" /*= Light the beacon of the ruins */),
    Keys("use"),
    Need(grp::BEACON4, 1),
    Wait(0.8),
    Say(Mongi, 0, "네 번째다! 이제 등대 문이 열렸을 거야! 우리가 해냈…… 어?" /*= That's the fourth! The lighthouse must be open now! We did i... huh? */),
    Say(Tori, CALM, "……몽이. 불빛에 뭐가 보여요. 누가, 서 있어요." /*= ...Mongi. There's something in the light. Someone is standing there. */),
    Show(grp::STATUES),
    Music(0),
    Goal("석상 사이를 지나 안쪽으로 가기" /*= Walk between the statues, deeper inside */),
    Keys(""),
    Need(grp::STATUES, 6),
    Wait(4.6),
    Lock,
    Cam([160.0, 4.6, 203.0], [160.0, 2.2, 216.0], 1.6),
    Wait(1.2),
    Say(Mongi, 0, "초원의 석상, 이 애들을 보고 깎은 거였구나." /*= So the statue in the meadow was carved to look like them. */),
    Say(Mongi, 0, "빈 받침대가 하나 더 있어. 이름표엔……"),
    Say(Tori, GASP, "'T-07'."),
    Stand(160.7, 208.2, -0.25),
    Girl(160.0, 211.0, 0.0, 2.9, 1),
    Cam([156.4, 4.1, 208.3], [160.5, 3.3, 209.7], 1.6),
    Say(Fox, 0, "별이 된 게 아니야. 혼자 타다가, 꺼진 거야."),
    Say(Tori, SAD, "당신이… 하나예요?"),
    Say(Fox, 0, "내가 만들었어. 여섯 명 전부. 그리고 너도."),
    Say(Fox, 0, "이상한 건…… 몸은 여기 남았는데, 여섯의 불이 어디로 갔는지는 나도 몰라." /*= What's strange is... their bodies stayed here, but where the six lights went, even I don't know. */),
    Say(Fox, 0, "너만은 꺼지게 하고 싶지 않았어. 그래서 다른 세계로 보냈어. 돌아오면 전부 잊어버리는 문으로." /*= I couldn't bear to see you go out, too. So I sent you to another world, through a door that makes you forget everything if you ever come back. */),
    Say(Fox, 0, "그런데 문이 닫힐 때, 그만 말해 버렸어. 별이 꺼지면 나를 찾아와 달라고." /*= But as the door was closing, I said it anyway. When the star goes out, come and find me. */),
    Say(Fox, 0, "넌 정말로 와 버렸네. 네가 떨어진 이 낯선 세계가, 네 고향이야." /*= And you really came. This strange world you fell into, Tori... it's your home. */),
    Say(Tori, HURT, "……"),
    Say(Mongi, 0, "토리! 마을 쪽 하늘이 새까매!!"),
    GirlGone,
    Sound(10),
    Shake(1.4),
    Mood(5, 4.0),
    Say(Hush, 0, "가지 마…… 토리…… 또…… 가 버리지…… 마……"),
    Say(Mongi, 0, "고요가 여기까지! 누리한테 돌아가자! 뛰어!!"),
    Free,
    Check(160.0, 203.0),
    Show(grp::FLEE),
    Goal("무너지는 유적에서 누리에게 달려가기"),
    Keys("run"),
    Music(3),
    Wall([0.0, -1.0], -232.0, 5.0),
    Play(sp::FLEE),
    Lock,
    Sound(13),
    Say(Nuri, 0, "우우———!"),
    Say(Tori, SAD, "몽이. 여기가 제 고향이래요. 그런데 하나도 기억이 안 나요." /*= Mongi. She says this is my home. But I don't remember any of it. */),
    Say(Mongi, 0, "그럼 새로 기억하면 되지. 첫 번째는 나잖아. '하늘에서 도토리가 떨어졌다!'" /*= Then make new memories. I'm the first one. "An acorn just fell out of the sky!" */),
    Dark(1.0),
    Calm(3.0),
    Wait(1.0),

    // ------------------------------------------------------------ 5. The night
    Save(5),
    Friend(1),
    Give(7),
    Hide(grp::TOWN),
    Lock,
    Place(0.0, 128.0, 3.14),
    Check(0.0, 129.0),
    Pal(2, 1.4, 129.4),
    Color(0.0, 34.0, 90.0),
    Mood(5, 0.0),
    Drain(0.35),
    Rise(-14.0, 6.0, 0.05),
    Music(10),
    Show(grp::FOLK),
    Bright(1.2),
    Title("5장", "고요의 밤"),
    Cam([6.0, 6.4, 121.0], [0.0, 3.6, 133.0], 0.0),
    Say(Moram, 0, "토리! 돌아왔구먼. 봉화가 꺼져 가네. 그늘이 등불을 하나씩 삼키고 있어."),
    Say(Songi, 0, "으악, 뒤에! 토리 가방에 그늘이 붙었어!" /*= Aaah, behind you! There's a shade on your bag! */),
    Say(Tori, HAPPY, "괜찮아요. 깜이예요. 추워서 그랬대요." /*= It's all right. This is Kkami. It was only cold. */),
    Say(Kkami, 0, "……안녕. 깜이야." /*= ...Hello. I'm Kkami. */),
    Say(Tori, FIRM, "제가 지킬게요. 등불이 꺼지면 다시 켜면 돼요."),
    Say(Moram, 0, "그 전에… 미처 못 나온 이웃이 넷 있네. 그늘 때문에 집 앞에서 꼼짝을 못 해."),
    Free,
    Show(grp::TRAPPED),
    Show(grp::TRAP_SHADES),
    Goal("그늘에 갇힌 이웃 네 명 구하기"),
    Keys("pulse"),
    Need(grp::TRAPPED, 4),
    Goal("광장으로 돌아가기"),
    Keys(""),
    Go(0.0, 133.0, 5.0),
    Check(0.0, 129.0),
    Lock,
    Cam([6.0, 6.4, 121.0], [0.0, 3.6, 133.0], 1.4),
    Say(Moram, 0, "모두 무사하구먼! 이제 새벽까지만 버티면 봉화가 살아날 걸세."),
    Say(Pyogo, 0, "토리, 떨려?"),
    Say(Tori, CALM, "네. 그래도 떨리는 불도, 꺼지진 않아요."),
    Free,
    Hide(grp::TRAPPED),
    Hide(grp::TRAP_SHADES),
    Pal(0, 0.0, 0.0),
    Show(grp::SIEGE),
    Goal("새벽까지 마을 등불 지키기"),
    Keys("siege"),
    Play(sp::SIEGE),
    Lock,
    Music(0),
    Cam([7.0, 5.4, 131.0], [0.0, 4.6, 141.0], 1.2),
    Say(Songi, 0, "그늘이 물러간다! 우리가 이겼어!"),
    Wait(0.6),
    Shake(1.6),
    Fx(crate::vfx::fx::QUAKE, 0.0, 0.0, 0.0, 1.2),
    Sound(10),
    Rise(12.0, 9.0, 0.10),
    Say(Hush, 0, "토리…… 거기…… 있었구나……"),
    Say(Tori, GASP, "너무 커… 막을 수가 없어요!"),
    Say(Mongi, 0, "토리! 비켜!!"),
    Slow(0.35, 0.6),
    White(0.25),
    Friend(2),
    Sound(14),
    Calm(3.0),
    Wait(0.8),
    Bright(1.6),
    Mood(8, 3.0),
    Face(0.3, 2.8, 0.05),
    Say(Tori, HURT, "몽이? 몽이!!"),
    Say(Mongi, 0, "헤헤… 구름은… 원래… 커다랗게… 막는 거야……"),
    Say(Mongi, 0, "봐… 내 불… 네가 나눠 준 거… 아직 있지……"),
    Say(Mongi, 0, "빛은… 나눠도……"),
    Friend(3),
    Music(1),
    Wait(2.2),
    Say(Tori, SAD, "……줄지 않아."),
    Pal(2, 0.0, 0.0),
    Say(Kkami, 0, "몽이…… 추워? 깜이가…… 안아 줄게." /*= Mongi... are you cold? Kkami... will hold you. */),
    Say(Moram, 0, "토리. 가지 않아도 되네. 별지기가 아니어도 좋아. 그냥 여기서 살아도 돼."),
    Say(Tori, CALM, "편지가 남아 있어요. 그리고 고요가 제 이름을 불렀어요."),
    Say(Tori, FIRM, "무서운 목소리가 아니었어요. 기다리는 목소리였어요."),
    Say(Moram, 0, "……가기 전에 다들 얼굴이나 보고 가게. 이번엔 배웅을 해야겠네. 여섯 번이나, 아무도 하지 않았으니."),
    Free,
    Hide(grp::FOLK),
    Show(grp::FAREWELL),
    Goal("마을 사람들에게 인사하기"),
    Keys("use"),
    Need(grp::FAREWELL, 5),
    Goal("북쪽 길목으로 가기"),
    Keys(""),
    Go(0.0, 168.0, 5.0),
    Lock,
    Face(2.9, 4.2, 0.14),
    Say(Kkami, 0, "깜이는 여기 있을게. 토리가 돌아올 때, 안 깜깜하게." /*= Kkami will stay here. So it won't be dark when Tori comes back. */),
    Say(Tori, CALM, "몽이. 다들 손을 흔들고 있어요."),
    Dark(1.2),
    Wait(1.0),

    // ------------------------------------------------------------ 6. The lighthouse
    Save(6),
    Friend(3),
    Give(7),
    Place(0.0, 193.0, 0.0),
    Check(0.0, 193.0),
    Color(0.0, 34.0, 90.0),
    Mood(5, 0.0),
    Drain(0.45),
    Rise(-6.0, 6.0, 0.05),
    Music(11),
    Show(grp::ROAD),
    Free,
    Bright(1.4),
    Title("6장", "하늘등대"),
    Goal("등대로 가는 길의 등불 여섯 개 밝히기"),
    Keys("use"),
    Need(grp::ROAD, 6),
    Goal("하늘등대로 가기"),
    Keys(""),
    Go(1.0, 262.0, 30.0),
    Check(1.0, 262.0),
    Shout(Tori, CALM, "몽이, 거의 다 왔어요. 등에 업혀서 자도 돼요.", 4.5),
    Go(5.0, 266.0, 5.0),
    Lock,
    Face(0.6, 3.6, 0.14),
    Say(Tori, CALM, "문이 안 보여요. 바람을 타고 한 바퀴 돌아볼게요. 꽉 잡아요, 몽이." /*= I can't see a door. Let's ride the wind once around. Hold on tight, Mongi. */),
    Free,
    Drafts(105, &[[9.0, 16.0, 270.0, 3.6, 50.0]]),
    Goal("별빛 고리를 따라 등대를 한 바퀴 돌기" /*= Follow the rings of starlight once around the lighthouse */),
    Keys("glide"),
    Run(sp::COURSE, &[[22.0, 44.0, 281.0, 0.0], [28.0, 39.0, 303.0, 0.0], [15.0, 34.0, 323.0, 0.0], [-10.0, 29.0, 324.0, 0.0], [-26.0, 24.4, 305.0, 0.0], [-17.0, 20.4, 288.0, 0.0]]),
    Hide(105),
    Goal("하늘등대로 가기"),
    Keys(""),
    Shout(Tori, CALM, "몽이, 봤어요? 구름 위로 별이 이만큼 있었어요." /*= Did you see, Mongi? There were this many stars above the clouds. */, 4.5),
    Go(-2.0, 289.0, 4.0),
    Check(-2.0, 288.0),
    Lock,
    Cam([-16.0, 24.0, 276.0], [0.0, 44.0, 300.0], 1.8),
    Wait(1.0),
    Say(Tori, CALM, "조용해요. ……여기서, 하나랑 살았던 걸까요." /*= It's quiet. ...Did I live here, with Hana? */),
    Free,
    Show(grp::ROOM),
    Goal("등대지기의 흔적 살펴보기"),
    Keys("use"),
    Need(grp::ROOM, 5),
    Lock,
    Cam([-16.0, 24.0, 276.0], [0.0, 44.0, 300.0], 1.8),
    Wait(1.0),
    Shake(1.2),
    Sound(10),
    Say(Hush, 0, "토리…… 토리…… 토리……"),
    Say(Tori, FIRM, "지금 갈게요!"),
    Free,
    Show(grp::CLIMB),
    Goal("고요보다 먼저 꼭대기에 오르기"),
    Keys("climb"),
    Play(sp::CLIMB),
    Check(0.0, 290.5),
    Lock,
    Music(12),
    Cam([0.0, 60.5, 287.5], [0.0, 63.0, 300.0], 1.6),
    Say(Hush, 0, "혼자…… 두지…… 마……"),
    Say(Tori, CALM, "편지를 가져왔어요. 하늘등대, 하나에게." /*= I brought a letter. To Hana, at the Sky Lighthouse. */),
    Free,
    Goal("고요의 심장에 닿기"),
    Keys("heart"),
    Play(sp::HEART),
    Lock,
    Music(1),
    Mood(3, 4.0),
    Calm(1.0),
    Stand(0.9, 290.6, -0.7),
    Girl(-0.7, 292.6, 0.0, 2.4, 0),
    Cam([3.6, 57.9, 294.2], [0.0, 57.1, 291.5], 1.6),
    Say(Hana, 0, "……그 노래, 기억하고 있었구나."),
    Say(Hana, 0, "널 보내고 매일 네 이름을 불렀어. 부르다 보니, 이름 말고는 아무 소리도 남지 않았어."),
    Say(Tori, SAD, "'등대에 오르지 마'도, '왜 안 와'도, 전부 하나였어요?" /*= "Don't climb the lighthouse" and "Why won't you come"... both of them were you? */),
    Say(Hana, 0, "……응. 오지 말라고 하면서, 매일 불렀어." /*= ...Yes. I told you to stay away, and I called you every day. */),
    Say(Hana, 0, "별이 꺼졌어. 이제 네가 타오르거나, 이 세계가 잠기거나. 둘뿐이야."),
    Say(Hana, 0, "미안해. 넌 그러려고 만든 게 아닌데. 정말 아닌데."),
    Goal(""),
    Play(sp::CHOICE),
    Say(Tori, STAR, "하나. 등불은 하나가 아니에요."),
    Say(Tori, STAR, "제가 지나온 길을 보세요."),
    Play(sp::SEND),
    Lock,
    Friend(1),
    Music(13),
    Mood(7, 5.0),
    Color(0.0, 300.0, 420.0),
    Sound(11),
    Cam([22.0, 66.0, 268.0], [0.0, 60.0, 300.0], 3.0),
    Wait(5.0),
    Stand(0.9, 290.6, -0.7),
    Cam([3.9, 57.9, 294.4], [0.0, 57.1, 291.4], 1.6),
    Say(Mongi, 0, "……으음. 누가 내 이름 불렀어?"),
    Say(Tori, HAPPY, "몽이!!"),
    Say(Hana, 0, "모두가 나눠 준 빛이라… 아무도 타 버리지 않는구나."),
    Say(Hana, 0, "육백 년 동안, 왜 물어볼 생각을 못 했을까. 도와 달라고."),
    Say(Tori, CALM, "하나. 아직 배달이 하나 남았어요." /*= Hana. There is one delivery left. */),
    Free,
    Perch(0.9, 56.0, 290.6, -0.7),
    Spot(89, 0, -0.7, 292.4, 0.0, "편지 건네기" /*= Hand over the letter */, &[]),
    Goal("하나에게 편지 건네기" /*= Give Hana her letter */),
    Keys("use"),
    Need(89, 1),
    Lock,
    Hide(89),
    Goal(""),
    Keys(""),
    Stand(0.9, 290.6, -0.7),
    Cam([3.9, 57.9, 294.4], [0.0, 57.1, 291.4], 1.6),
    Sound(9),
    Say(Tori, HAPPY, "하늘등대, 하나에게. 배달 완료예요." /*= To Hana, at the Sky Lighthouse. Delivered. */),
    Say(Hana, 0, "\u{201c}하나에게. 별이 꺼지면, 이번엔 제가 찾아갈게요. 토리가.\u{201d}" /*= "Dear Hana. When the star goes out, this time I'll come and find you. Tori." */),
    Say(Hana, 0, "……다녀왔어, 라고 말해 줄래?"),
    Say(Tori, HAPPY, "다녀왔습니다, 하나."),
    Dark(2.0),
    Wait(1.6),

    // ------------------------------------------------------------ Epilogue
    Save(7),
    Friend(1),
    Give(7),
    Lock,
    Place(0.0, 126.0, 3.0),
    Check(0.0, 126.0),
    Color(0.0, 200.0, 460.0),
    Mood(1, 0.0),
    Music(5),
    Show(grp::FOLK),
    Show(grp::PARTY),
    Pal(2, -1.6, 126.4),
    Girl(2.2, 124.6, 0.0, 3.3, 0),
    Bright(1.6),
    Title("에필로그", "배달 로봇 토리"),
    Cam([1.6, 5.2, 121.2], [0.8, 4.0, 125.6], 0.0),
    Say(Mongi, 0, "토리! 오늘 편지 아홉 통! 바람이 좋으니까, 하늘에서 배달하자!" /*= Tori! Nine letters today! The wind is good, so let's deliver them from the sky! */),
    Say(Kkami, 0, "깜이도! 깜이도 날래!" /*= Kkami too! Kkami wants to fly, too! */),
    Say(Hana, 0, "천천히 다녀와. 난 이제, 기다리는 게 무섭지 않거든."),
    Free,
    Music(7),
    Drafts(105, &[[0.0, 0.5, 135.0, 3.6, 34.0], [-1.0, 0.5, 175.0, 3.6, 33.0], [-4.0, 0.5, 113.0, 3.6, 33.0]]),
    Goal("바람을 타고 지붕 위로 편지 떨어뜨리기" /*= Ride the wind and drop the letters over the roofs */),
    Keys("glide"),
    Run(sp::COURSE, &[[16.0, 28.0, 128.0, 0.0], [27.0, 23.4, 147.0, 0.0], [13.0, 18.0, 169.0, 0.0], [-14.0, 27.0, 167.0, 0.0], [-26.0, 22.4, 149.0, 0.0], [-19.0, 17.4, 128.0, 0.0], [12.0, 27.0, 111.0, 0.0], [34.0, 22.0, 125.0, 0.0], [31.0, 17.4, 146.0, 0.0]]),
    Hide(105),
    Goal("하나에게 돌아가기" /*= Go back to Hana */),
    Keys(""),
    Go(0.6, 127.4, 4.5),
    Lock,
    Music(5),
    Sound(9),
    Face(0.5, 3.6, 0.12),
    Wait(0.4),
    Say(Tori, HAPPY, "배달 완료예요!" /*= All delivered! */),
    Say(Kkami, 0, "그럼 놀자! 깜이 숨는다! 열까지 세!" /*= Then let's play! Kkami hides! Count to ten! */),
    Free,
    Goal("숨은 깜이 찾기 (킥킥 웃는 소리가 나는 쪽으로)" /*= Find Kkami (follow the giggles) */),
    Run(sp::SEEK, &[[-22.6, 137.0, 0.0, 0.0], [-15.6, 174.6, 0.0, 0.0], [27.4, 157.4, 0.0, 0.0], [24.6, 118.4, 0.0, 0.0]]),
    Goal("하나에게 돌아가기" /*= Go back to Hana */),
    Go(0.6, 127.4, 4.5),
    Lock,
    Face(0.5, 3.6, 0.12),
    Say(Tori, CALM, "어, 가방에 여섯 통이 더 있어요." /*= Oh, there are six more in the bag. */),
    Say(Hana, 0, "그건 내가 썼어. 너무 늦은 편지지만… 같이 가 줄래?"),
    Dark(1.0),
    GirlGone,
    Place(160.0, 199.0, 0.0),
    Check(160.0, 199.0),
    Mood(7, 0.0),
    Music(1),
    Show(grp::STATUES),
    Girl(160.0, 208.5, 0.0, 3.14, 0),
    Bright(1.4),
    Free,
    Goal("여섯 형제 곁을 지나며 편지 전하기" /*= Walk past your six siblings and give them their letters */),
    Keys(""),
    Need(grp::STATUES, 6),
    Wait(4.8),
    Lock,
    Cam([160.0, 5.0, 200.0], [160.0, 2.6, 213.0], 1.6),
    Sound(12),
    Say(Hana, 0, "잘 자, 얘들아. 그리고… 좋은 아침이야."),
    Say(Tori, HAPPY, "하나. 저 빈 받침대는요?"),
    Say(Hana, 0, "화분을 올려 두자. 도토리를 심어서."),
    Play(sp::CREDITS),
    GirlGone,
];
/// The command at a place in both parts together.
pub fn cmd(i: usize) -> Option<&'static C> {
    let n = SCRIPT.len();
    let m = n + PART2.len();
    let k = m + PART3.len();
    if i < n { Some(&SCRIPT[i]) } else if i < m { Some(&PART2[i - n]) } else if i < k { Some(&PART3[i - m]) } else if i - k < PART4.len() { Some(&PART4[i - k]) } else { None }
}
use crate::story2::PART2;
use crate::story3::PART3;
use crate::story4::PART4;

/// What one reads on the statues, in the order that one reads them.
pub static STATUES: [&str; 6] = [
    "T-01. 처음으로 불을 켠 아이. 한 해를 꼬박 혼자 밝혔다. \u{201c}하나, 저 잘했죠?\u{201d}" /*= T-01. The first to light the lamp. Shone alone for a whole year. "Hana, didn't I do well?" */,
    "T-02. 추위를 많이 탔다. \u{201c}위는 조금 춥지만 괜찮아요.\u{201d}",
    "T-03. 새들에게 이름을 붙여 줬다. \u{201c}오늘은 아무도 안 왔어요. 내일은 오겠죠.\u{201d}",
    "T-04. 노래를 좋아했다. \u{201c}자장가를 불러 봤어요. 대답은 없었어요.\u{201d}",
    "T-05. 말이 없었다. 벽에 하나의 얼굴을 삼만 번 그렸다.",
    "T-06. 마지막 기록. \u{201c}하나. 다음 아이는, 혼자 두지 말아 주세요.\u{201d}",
];

/// What they answer when a letter comes at last.
pub static REPLIES: [&str; 6] = [
    "편지가 빛난다. 돌로 된 T-01의 어깨가 조금 으쓱해 보인다." /*= The letter glows. T-01's stone shoulders look a little prouder. */,
    "T-02의 품에 편지를 넣어 준다. 돌이 조금 따뜻하다." /*= You tuck the letter into T-02's arms. The stone feels a little warmer. */,
    "T-03 앞에 편지를 놓자마자, 새 한 마리가 내려앉는다." /*= The moment you set down T-03's letter, a bird lands on it. */,
    "T-04의 편지는 노래다. 소리 내어 읽으니, 유적이 조금 틀리게 따라 부른다." /*= T-04's letter is a song. You read it aloud, and the ruins sing it back, a little off key. */,
    "T-05의 편지에는 글 대신 그림이 있다. 하나가 그린 T-05의 얼굴이다." /*= T-05's letter has no words, only a drawing. Hana drew T-05's face. */,
    "T-06에게 온 편지의 첫 줄. \u{201c}다음 아이는, 혼자가 아니었어.\u{201d}" /*= The first line of T-06's letter: "The next one was not alone." */,
];
/// Hana's diary, in pieces.
pub static DIARY: [&str; 3] = [
    "\u{201c}토리가 물었다. '하나, 앞의 여섯은 어디 갔어요?' 나는 대답하지 못했다.\u{201d}",
    "\u{201c}등대는 별을 하나만 태운다. 내가 그렇게 만들었다. 내가 잘못 만들었다.\u{201d}",
    "\u{201c}다른 세계로 가는 문을 찾았다. 보내고 나면, 다시는 부를 수 없다.\u{201d}",
];
/// The voices along the road to the lighthouse.
pub static ROAD: [&str; 6] = [
    "T-01: \u{201c}이 길, 나도 걸었어. 신나서 뛰어갔지.\u{201d}",
    "T-02: \u{201c}난 자꾸 뒤를 돌아봤어. 누가 배웅해 줄까 하고.\u{201d}",
    "T-03: \u{201c}새가 한 마리 따라왔어. 이름은 하나라고 지었어.\u{201d}",
    "T-04: \u{201c}노래를 부르면서 걸으면 덜 무서워.\u{201d}",
    "T-05: (말없이 네 옆을 나란히 걷는다.)",
    "T-06: \u{201c}있잖아. 난 사실, 가기 싫었어.\u{201d}",
];
/// What is left of the keeper's life under the lighthouse.
pub static ROOM: [&str; 5] = [
    "작은 침대 일곱 개. 여섯 개는 이불이 개어져 있고, 하나는 누가 방금 일어난 것처럼 구겨져 있다.",
    "문틀에 새긴 키 재기 눈금. T-01부터 T-07까지, 전부 같은 높이다. 그래도 해마다 새로 그었다.",
    "작업대 위의 도토리 모자 본. 귀퉁이에 적혀 있다. '이번엔 머리가 크니까 조금 더 넉넉하게.'",
    "벽을 가득 채운 달력. 토리를 보낸 날부터 하루도 빠짐없이 동그라미가 쳐져 있다. '혹시 오늘?'",
    "빈 가면 상자. 안쪽에 삐뚤삐뚤한 글씨. '하나에게. 울 때 쓰세요. 우는 거 비밀로 해 줄게요. 토리.'",
];
pub fn at_door(k: u32) -> &'static [(Who, u32, &'static str)] {
    match k {
        0 => &[(Nobody, 0, "빨간 모자 아주머니: 어머, 배달이라니 얼마 만이야. 등대가 꺼진 뒤론 아무도 문을 안 두드렸는데."), (Tori, HAPPY, "똑똑! 앞으로는 제가 두드릴게요.")],
        1 => &[(Nobody, 0, "파란 모자 청년: 여우 가면 쓴 사람, 봤어? 밤마다 지붕에서 등대를 보더라고. 꼭 누굴 배웅하는 것처럼.")],
        2 => &[(Nobody, 0, "금빛 모자 할머니: 고맙다. 옛날에도 꼭 너 같은 애가 심지를 가져다줬는데. 백 년 전이던가, 이백 년 전이던가."), (Tori, GASP, "할머니, 연세가…?")],
        _ => &[(Nobody, 0, "초록 모자 아이: 로봇도 무서운 거 있어?"), (Tori, CALM, "있어요. 편지가 안 도착하는 거요.")],
    }
}
pub fn farewell(who: u32) -> &'static [(Who, u32, &'static str)] {
    match who {
        3 => &[(Moram, 0, "이 등불을 가져가게. 아니, 들고 가란 게 아니고. 여기 켜 두고 있을 테니, 위에서 보고 있으란 말일세.")],
        4 => &[(Songi, 0, "숨바꼭질 약속했잖아. 이번엔 내가 술래 할게. 백까지 셀 거야. 백까지 세면… 와야 돼.")],
        5 => &[(Pyogo, 0, "안 울거든? 버섯은 원래 축축하거든?"), (Tori, HAPPY, "저도요. 화면에 습기가 좀 찼어요.")],
        6 => &[(Neutari, 0, "우는 사람 만나면, 도망치지 말고 옆에 있어 줘. 나한테 해 준 것처럼.")],
        _ => &[(Nobody, 0, "금빛 모자 할머니: 제일 작은 불이 제일 멀리 보인단다. 우린 여기서 다 보고 있을게.")],
    }
}
pub fn neighbour(k: u32) -> &'static [(Who, u32, &'static str)] {
    match k {
        0 => &[(Nobody, 0, "빨간 모자 아주머니: 아이고, 살았네! 그늘이 창문만 들여다봐서 나갈 수가 있어야지!"), (Tori, FIRM, "광장으로 가세요. 등불 옆은 안전해요.")],
        1 => &[(Nobody, 0, "파란 모자 청년: 나, 나 하나도 안 무서웠어! …손 좀 잡아 줄래?")],
        2 => &[(Nobody, 0, "금빛 모자 할머니: 네 불빛, 꼭 우리 어머니가 말하던 별지기 같구나."), (Tori, CALM, "저는 배달 로봇이에요, 할머니.")],
        _ => &[(Nobody, 0, "초록 모자 아이: 엄마가 그랬어. 어두울 땐 제일 작은 불이 제일 멀리 보인대.")],
    }
}

/// What a scrap of memory says, of both parts.
pub fn shard_text(k: u32) -> &'static str {
    if k < 12 { SHARDS[k as usize] } else if k < 24 { crate::story2::SHARDS2[k as usize - 12] } else { crate::story3::SHARDS3[(k as usize - 24).min(7)] }
}
/// The twelve scraps of memory hidden around the world.
pub static SHARDS: [&str; 12] = [
    "\u{201c}네 모자는 도토리로 만들었어. 도토리는 숲이 되거든.\u{201d}",
    "\u{201c}T-07, 첫 부팅. 첫마디가 '안녕하세요'였다. 앞의 여섯도 그랬다.\u{201d}",
    "\u{201c}별지기 말고, 배달 로봇으로 만들어 볼까. 어디든 갈 수 있게.\u{201d}",
    "\u{201c}촌장네 꼬마가 토리와 숨바꼭질을 했다. 이름이 모람이라던가.\u{201d}",
    "\u{201c}숨는 법을 가르쳐 줬어. 언젠가 정말 숨어야 할지도 모르니까.\u{201d}",
    "\u{201c}누리 등에 셋이 탔다. 토리가 처음으로 소리 내어 웃었다.\u{201d}",
    "\u{201c}바람이 좋은 날. 이런 날이 백 년쯤 계속되면 좋겠다.\u{201d}",
    "\u{201c}토리가 가면을 만들어 줬다. 울 때 쓰라고. 오늘은 하루 종일 벗지 못했다.\u{201d}" /*= "Tori made me a mask, to wear when I cry. Today I couldn't take it off all day." */,
    "\u{201c}노래를 다섯 음으로 줄였다. 이 정도면 기억이 지워져도 남겠지.\u{201d}",
    "\u{201c}여섯 번째 받침대 옆에 하나를 더 만들었다. 쓰지 않을 거다. 절대로.\u{201d}",
    "\u{201c}토리를 보냈다. 문이 닫히기 전에 손을 흔들었다. 나도 흔들었다.\u{201d}",
    "\u{201c}오늘도 이름을 불렀다. 토리. 토리. 메아리가 검게 변했다.\u{201d}",
];

/// What people say when the robot stops to talk.
pub fn chat(who: Who, chapter: u32) -> &'static [(Who, u32, &'static str)] {
    match (who, chapter) {
        (Moram, 0..=2) => &[(Moram, 0, "등대는 저 북쪽 하늘 끝에 있네. 여기서도 보이지. 꺼진 뒤로는 새까맣지만.")],
        (Moram, 3) => &[(Moram, 0, "내가 아주 어릴 때 자네 같은 친구와 숨바꼭질을 한 것 같은데. 허허, 꿈이었겠지.")],
        (Moram, 7..=9) => &[(Moram, 0, "이제 생각났네. 자네, 숨을 때 불을 안 끄는 바람에 늘 제일 먼저 들켰지!"), (Tori, HAPPY, "그건 기억하지 말아 주세요.")],
        (Moram, _) => &[(Moram, 0, "버티세. 새벽은 늘 왔으니까.")],
        (Songi, 0..=2) => &[(Songi, 0, "여우 가면 언니가 숨는 법을 알려 줬어. 누구한테 배웠냐니까, 울었어.")],
        (Songi, 7..=9) => &[(Songi, 0, "하나 언니가 이제 가면 안 써! 웃으면 엄청 예뻐.")],
        (Songi, _) => &[(Songi, 0, "토리, 등대 갔다 오면 또 숨바꼭질하자. 꼭이야.")],
        (Pyogo, 7..=9) => &[(Pyogo, 0, "나도 커서 배달 로봇 될 거야!"), (Tori, HAPPY, "버섯도 될 수 있어요. 아마도요.")],
        (Pyogo, _) => &[(Pyogo, 0, "버섯 지붕에서 뛰면 하늘까지 가. 진짜야. 나 구름 만졌어.")],
        (Neutari, 7..=9) => &[(Neutari, 0, "밤이 와도 이제 안 무서워. 등대가 깜빡깜빡 인사하거든.")],
        (Neutari, _) => &[(Neutari, 0, "……조용한 건 싫어. 조용하면 자꾸 누가 우는 소리가 들려.")],
        (Hana, _) => &[(Hana, 0, "여섯 아이 석상에 꽃을 두고 왔어. T-03 앞에는 새가 앉아 있더라.")],
        _ => &[(Nobody, 0, "……")],
    }
}

/// What a kid says when found.
pub fn found(kid: u32) -> &'static [(Who, u32, &'static str)] {
    match kid {
        0 => &[(Songi, 0, "들켰다! 쉿, 여우 가면 언니가 알려 준 명당인데."), (Tori, CALM, "여우 가면이요?"), (Songi, 0, "응. 가끔 지붕 위에서 등대만 봐. 맨날 슬퍼 보여.")],
        1 => &[(Pyogo, 0, "으악! 할아버지한테 이르지 마! …어? 너, 벽화에 있는 애다!"), (Tori, GASP, "벽화요?")],
        _ => &[(Neutari, 0, "흑… 갑자기 다 회색이 됐어. 무서워서 못 나가고 있었어."), (Tori, HAPPY, "이제 괜찮아요. 불을 하나 줄게요. 나눠도 줄지 않거든요.")],
    }
}
