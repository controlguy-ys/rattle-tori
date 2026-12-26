// Every word on the page that is not part of the story, in English and in Korean. The story itself is
// written in Korean inside the game; en.json holds its English, looked up by the Korean line.
const K = (...k) => k.map(x => `<kbd>${x}</kbd>`).join('');
export const UI = {
  en: {
    title: 'Tori and the Dark Lighthouse', logo: 'Tori and the<br>Dark Lighthouse', loading: 'Painting the sky', start: 'Start', resume: 'Continue', fresh: 'Start over', garden: 'Garden of Light', again: 'Try again', cannot: 'This browser cannot run the game',
    menu: 'Menu', light: 'Light', seeds: 'Star seeds', shards: 'Memory shards', back: 'Resume', quit: 'Main menu', saved: 'Saved', close: 'Close', cancel: 'Cancel', yes: 'OK',
    jump: 'Jump', share: 'Share', pulse: 'Pulse', dim: 'Dim', rest: 'Rest', beat: 'Now', move: 'Move', alone: 'Become a star alone', all: 'Ask everyone',
    // Pages of the menu.
    journal: 'Journal', settings: 'Settings', chapters: 'Chapters', log: 'Dialogue log', photo: 'Photo mode', full: 'Full screen', window: 'Leave full screen', nolog: 'Nothing said yet',
    // Questions.
    askFresh: 'Start over from the beginning?', askReset: 'Set everything back to its defaults?', askEngine: 'Reload to change the renderer?', reload: 'Reload', reset: 'Reset to defaults',
    // Settings.
    sound: 'Sound', picture: 'Picture', controls: 'Controls', text: 'Text', comfort: 'Comfort',
    music: 'Music', fx: 'Sounds', engine: 'Renderer', rays: 'Ray tracing', classic: 'Classic', view: 'Ray view', quality: 'Resolution', auto: 'Auto', low: 'Low', mid: 'Medium', high: 'High', best: 'Best', fps: 'Show FPS',
    look: 'Look speed', invertX: 'Invert left and right', invert: 'Invert up and down', rumble: 'Vibration', lefty: 'Left-handed touch',
    language: 'Language', pace: 'Dialogue speed', slow: 'Slow', normal: 'Normal', fast: 'Fast', instant: 'Instant', autoLines: 'Auto-advance', size: 'Text size', size1: 'Normal', size2: 'Large', size3: 'Largest',
    shake: 'Camera shake', soft: 'Softer flashes', assist: 'Light never runs out', lead: 'Following view and easier jumps', on: 'On', off: 'Off', less: 'Less', more: 'More',
    // The journal.
    memories: 'Memories', creatures: 'Creatures', flowers: 'Star flowers', journey: 'Journey', played: 'Play time', unknown: 'Not found yet', hours: (h, m) => h ? `${h} h ${m} min` : `${m} min`,
    // Chapters.
    parts: ['Part One', 'Part Two', 'Part Three', 'Part Four'], chapter: n => `Chapter ${n}`, fall: 'Prologue', epilogue: 'Epilogue', roam: 'After the story', here: 'You are here',
    // Photo mode.
    shutter: 'Take photo', frame: 'Frame', hide: 'Hide controls', filter: 'Filter', up: 'Up', down: 'Down', filters: { none: 'Natural', lamp: 'Lamplight', moon: 'Moonlight', letter: 'Old letter', ink: 'Ink', dream: 'Dream' },
    lens: ['Ray tracing on', 'Off | On', 'Shadow rays', 'Bounced light', 'Mirror rays', 'Ray tracing off'],
  },
  ko: {
    title: '토리와 꺼진 등대', logo: '토리와<br>꺼진 등대', loading: '하늘섬을 그리는 중', start: '시작하기', resume: '이어하기', fresh: '처음부터', garden: '빛의 정원', again: '다시 불러오기', cannot: '이 브라우저에서는 실행할 수 없어요',
    menu: '메뉴', light: '불빛', seeds: '별씨앗', shards: '기억 조각', back: '계속하기', quit: '처음 화면으로', saved: '저장됨', close: '닫기', cancel: '취소', yes: '확인',
    jump: '점프', share: '나누기', pulse: '파동', dim: '낮추기', rest: '쉬기', beat: '지금', move: '이동', alone: '혼자 별이 된다', all: '모두에게 부탁한다',
    journal: '수첩', settings: '설정', chapters: '장 고르기', log: '지난 대화', photo: '사진 찍기', full: '전체 화면', window: '전체 화면 끄기', nolog: '아직 나눈 말이 없어요',
    askFresh: '처음부터 다시 시작할까요?', askReset: '모든 설정을 처음 값으로 돌릴까요?', askEngine: '그리는 방식을 바꾸려면 다시 불러와야 해요', reload: '다시 불러오기', reset: '처음 값으로',
    sound: '소리', picture: '화면', controls: '조작', text: '글자', comfort: '편안함',
    music: '음악', fx: '효과음', engine: '그리는 방식', rays: '레이트레이싱', classic: '기본', view: '광선 보기', quality: '화질', auto: '자동', low: '낮음', mid: '보통', high: '높음', best: '최고', fps: 'FPS 표시',
    look: '시점 속도', invertX: '시점 좌우 반전', invert: '시점 위아래 반전', rumble: '진동', lefty: '왼손잡이 터치',
    language: '언어', pace: '대사 속도', slow: '느리게', normal: '보통', fast: '빠르게', instant: '바로', autoLines: '자동 넘김', size: '글자 크기', size1: '보통', size2: '크게', size3: '아주 크게',
    shake: '화면 흔들림', soft: '번쩍임 줄이기', assist: '불빛이 줄지 않기', lead: '따라오는 시점, 쉬운 점프', on: '켬', off: '끔', less: '줄이기', more: '늘리기',
    memories: '기억', creatures: '친구들', flowers: '별꽃', journey: '걸어온 길', played: '플레이 시간', unknown: '아직 못 찾았어요', hours: (h, m) => h ? `${h}시간 ${m}분` : `${m}분`,
    parts: ['1부', '2부', '3부', '4부'], chapter: n => `${n}장`, fall: '프롤로그', epilogue: '에필로그', roam: '이야기가 끝난 뒤', here: '지금 여기',
    shutter: '사진 찍기', frame: '테두리', hide: '버튼 숨기기', filter: '필터', up: '위로', down: '아래로', filters: { none: '그대로', lamp: '등불', moon: '달빛', letter: '옛 편지', ink: '먹', dream: '꿈결' },
    lens: ['레이트레이싱 켬', '끔 | 켬', '그림자 광선', '반사된 빛', '거울 광선', '레이트레이싱 끔'],
  },
};
// The titles of the chapters, by the numbers the game gives them. The Korean ones are the game's own lines, so
// that en.json, where it knows a title, decides how it is called in English; the second is for those it does not know.
export const CHAPTERS = {
  0: ['하늘에서', 'Falling'], 1: ['하늘에서 떨어진 도토리', 'An Acorn from the Sky'], 2: ['색을 잃은 마을', 'The Village That Lost Its Color'], 3: ['멈춰 버린 바람', 'The Wind That Stopped'], 4: ['해가 뜨지 않는 유적', 'The Ruins Where No Sun Rises'], 5: ['고요의 밤', 'The Night of the Hush'], 6: ['하늘등대', 'The Sky Lighthouse'], 7: ['배달 로봇 토리', 'Tori the Delivery Robot'],
  8: ['별 너머의 목소리', 'A Voice from Beyond the Stars'], 9: ['멈춘 별정거장', 'The Star Station Stands Still'], 10: ['오로라의 밤', 'The Night of the Aurora'], 11: ['거꾸로 흐르는 모래', 'Sand That Flows Upward'], 12: ['시간이 멈춘 도서관', 'The Library Where Time Stopped'], 13: ['이름을 훔치는 숲', 'The Wood That Steals Names'], 14: ['유령들의 무도회', "The Ghosts' Ball"], 15: ['구름 아래', 'Below the Clouds'], 16: ['비 내리는 도시', 'The City of Rain'], 17: ['또리', 'Dori'], 18: ['두 개의 등대', 'Two Lighthouses'], 19: ['별열차 정기 노선', 'The Star Train, Regular Service'],
  22: ['사흘째 밤', 'The Third Night'], 23: ['걸어 다니는 호수', 'The Lake That Walks'], 24: ['물속의 눈', 'Eyes in the Water'], 25: ['양 세는 골짜기', 'The Valley That Counts Sheep'], 26: ['잠도둑들', 'The Sleep Thieves'], 27: ['코 고는 산', 'The Mountain That Snores'], 28: ['쉿!', 'Hush!'], 29: ['불을 끄는 밤', 'The Night We Put Out the Lights'], 30: ['밤의 품', "In Night's Arms"], 31: ['여덟 음의 자장가', 'A Lullaby of Eight Notes'], 32: ['잘 잤어?', 'Sleep Well?'],
  33: ['밤의 질문', ''], 34: ['이상 없습니다', ''], 35: ['괜찮아요', ''], 36: ['날아가는 연습', ''], 43: ['딸꾹질하는 산', ''], 37: ['아무도 없는 무대', ''], 38: ['이름 없는 색', ''], 39: ['여섯째가 좋아하는 것', ''], 44: ['고래 우체국', ''], 40: ['여섯 병의 밤', ''], 41: ['삼 분', ''], 42: ['다녀올게요', ''],
};
// The worlds, by their numbers, and the places where memory shards lie.
export const WORLDS = {
  en: ['Sky Isles', 'Star Station', 'The Golden Desert', 'The Haunted Wood', 'Below the Clouds', 'The City of Rain', 'Garden of Light', 'Mirror Lake', 'The Snoring Mountain', 'Firefly Valley', "Night's Dream"],
  ko: ['하늘섬', '별정거장', '금빛 사막', '유령 숲', '구름 아래', '비 내리는 도시', '빛의 정원', '거울호수', '코 고는 산', '반딧불 골짜기', '밤의 꿈'],
};
export const PLACE = {
  en: { meadow: 'Meadow Isle', village: 'Mushroom Village', canyon: 'Windy Gorge', ruins: 'Crystal Ruins', tower: 'Sky Lighthouse', snow: 'Star Station', sand: 'Golden Desert', wood: 'Haunted Wood', deep: 'Below the Clouds', city: 'City of Rain', lake: 'Mirror Lake', valley: 'Firefly Valley', mountain: 'Snoring Mountain', night: "Night's Dream" },
  ko: { meadow: '초원섬', village: '버섯마을', canyon: '바람 협곡', ruins: '수정 유적', tower: '하늘등대', snow: '별정거장', sand: '금빛 사막', wood: '유령 숲', deep: '구름 아래', city: '비 내리는 도시', lake: '거울호수', valley: '반딧불 골짜기', mountain: '코 고는 산', night: '밤의 꿈' },
};
// How to use photo mode, by what the player holds.
export const PHOTO_HELP = {
  en: { keys: `${K('W', 'A', 'S', 'D')} move ${K('Q', 'E')} height ${K('Drag', 'Arrows')} turn ${K('Wheel')} zoom`, pad: '<kbd>LS</kbd> move <kbd>LT</kbd><kbd>RT</kbd> height <kbd>RS</kbd> turn <kbd>LB</kbd><kbd>RB</kbd> zoom', touch: 'Swipe to turn, pinch to zoom' },
  ko: { keys: `${K('W', 'A', 'S', 'D')} 이동 ${K('Q', 'E')} 높이 ${K('드래그', '방향키')} 돌리기 ${K('휠')} 확대`, pad: '<kbd>LS</kbd> 이동 <kbd>LT</kbd><kbd>RT</kbd> 높이 <kbd>RS</kbd> 돌리기 <kbd>LB</kbd><kbd>RB</kbd> 확대', touch: '밀어서 돌리고, 벌려서 확대' },
};
// Hints are written once with keys. For a gamepad the keys in them are swapped for its buttons; LS and RS are its sticks.
const SWAP = { Space: 'A', E: 'X', F: 'B', Shift: 'LT', Z: '↓', P: '↑', H: 'Y', R: '←', L: 'View', Esc: 'Menu', Enter: 'A' };
// What is printed on the buttons of other makers, at the same place.
const MAKER = { sony: { A: '✕', B: '○', X: '□', Y: '△', LB: 'L1', RB: 'R1', LT: 'L2', RT: 'R2', LS: 'L', RS: 'R', View: 'Create', Menu: 'Options' }, nintendo: { A: 'B', B: 'A', X: 'Y', Y: 'X', LB: 'L', RB: 'R', LT: 'ZL', RT: 'ZR', LS: 'L', RS: 'R', View: '−', Menu: '+' } };
export const button = (name, maker) => MAKER[maker]?.[name] ?? name;
export const forPad = (html, maker) => html
  .replace(/<kbd>W<\/kbd><kbd>A<\/kbd><kbd>S<\/kbd><kbd>D<\/kbd>|<kbd>A<\/kbd><kbd>D<\/kbd>/g, '<kbd>LS</kbd>').replace(/<kbd>(Mouse|마우스)<\/kbd><kbd>(Arrows|방향키)<\/kbd>/g, '<kbd>RS</kbd>')
  .replace(/<kbd>([^<]+)<\/kbd>/g, (_, k) => `<kbd class="pad">${button(SWAP[k] ?? k, maker)}</kbd>`);
// How to do things: with keys, and with fingers.
export const HELP = {
  en: {
    move: [K('W', 'A', 'S', 'D') + ' move ' + K('Mouse', 'Arrows') + ' look', 'Left stick to move, swipe to look'], jump: [K('Space') + ' jump', 'Jump button'], use: ['Go close and press ' + K('E'), 'Go close and tap Share'], look: ['Follow the diamond ' + K('H') + ' turn to it', 'Follow the diamond. Tap the goal to turn to it'], spring: ['Step on a mushroom to bounce high', 'Step on a mushroom to bounce high'],
    glide: ['Hold ' + K('Space') + ' in the air to glide', 'Hold Jump in the air to glide'], run: ['Keep running', 'Keep running'], listen: ['Look for the places where notes rise', 'Look for the places where notes rise'], draft: ['Hold ' + K('Space') + ' in the rising wind', 'Hold Jump in the rising wind'], whale: [K('A', 'D') + ' dodge left and right', 'Dodge with the stick'],
    dim: [K('Shift') + ' dim your light and sneak', 'Dim your light and sneak'], pulse: [K('F') + ' pulse of light', 'Pulse button'], mirror: [K('E') + ' turn the mirror', 'Share button turns the mirror'], simon: [K('E') + ' ring the crystals in order', 'Share button rings the crystals in order'], signal: ['Go where the bar fills and the beeps quicken', 'Go where the bar fills and the beeps quicken'], tick: ['Go where the ticking quickens', 'Go where the ticking quickens'],
    seek: ['Look behind houses and between trees', 'Look behind houses and between trees'], cold: ['The cold eats your light. Warm up by a fire, light it with ' + K('E'), 'The cold eats your light. Warm up by a fire'], ice: ['Ice is slippery. Turn early', 'Ice is slippery. Turn early'], sled: ['The sand slides. Turn early', 'The sand slides. Turn early'], carry: [K('Shift') + ' shield the ember when the wind blows. Reach the next fire before it dies', 'Dim to shield the ember when the wind blows. Reach the next fire before it dies'],
    dash: [K('A', 'D') + ' dodge ' + K('Space') + ' jump ' + K('Shift') + ' duck', 'Stick to dodge, Jump, and Dim to duck'], storm: ['Hide behind rocks in a gust, run when it drops', 'Hide behind rocks in a gust, run when it drops'], flip: ['The steps swap each time you jump. Jump while the next one is missing', 'The steps swap each time you jump. Jump while the next one is missing'], woods: ['Walk through the gate that fits the sign', 'Walk through the gate that fits the sign'], dance: ['Stand on the tile that lights up', 'Stand on the tile that lights up'],
    guess: ['Find who the letter describes and press ' + K('E'), 'Find who the letter describes and tap Share'], swim: ['Hold ' + K('Space') + ' to swim up, let go to sink', 'Hold Jump to swim up, let go to sink'], eye: ['Hold still while the eye is open. Rocks hide you', 'Hold still while the eye is open. Rocks hide you'], lamps: [K('E') + ' also flips the lamps on both sides', 'Share also flips the lamps on both sides'], rush: ['Reach the next house before the bar runs out', 'Reach the next house before the bar runs out'],
    lift: ['Wait for the moving steps. Lightning strikes the glowing rings', 'Wait for the moving steps. Lightning strikes the glowing rings'], static: [K('Space') + ' leap over the waves. Go forward when the wind drops', 'Jump over the waves. Go forward when the wind drops'], letters: ['Walk up to the letters and catch them', 'Walk up to the letters and catch them'], siege: [K('F') + ' drive off shades ' + K('E') + ' relight lanterns', 'Pulse drives them off, Share relights lanterns'], climb: ['The steps crumble. Keep going up!', 'The steps crumble. Keep going up!'], heart: [K('F') + ' hit each tear twice ' + K('Space') + ' leap over the waves', 'Pulse each tear twice, jump over the waves'],
    lens: [K('R') + ' change what the rays show', 'Tap the label to change what the rays show'], photo: [K('P') + ' photo mode', 'Tap the camera for photo mode'],
    catch: ['Be where the ring closes', 'Be where the ring closes'], water: ['Look at the water, not at the air', 'Look at the water, not at the air'], ghost: ['They show only in the water. Dodge, or ' + K('F') + ' pulse', 'They show only in the water. Dodge, or tap Pulse'],
    rest: [K('Z') + ' sit down', 'Tap Rest to sit down'], boat: [K('A', 'D') + ' steer the boat. Brush the lotuses', 'Steer with the stick. Brush the lotuses'], sheep: [K('E') + ' pet, then walk slowly so they keep up', 'Tap Share to pet, then walk slowly so they keep up'],
    count: [K('Space') + ' or ' + K('E') + ' the moment a sheep clears the fence', 'Tap the moment a sheep clears the fence'], glim: ['Hold ' + K('Shift') + ' to dim. Some steps show only in the dark', 'Tap Dim. Some steps show only in the dark'],
    stare: ['Do not look away from her', 'Do not look away from her'], glass: ['Compare with the mirror', 'Compare with the mirror'], hush: ['Walk while it snores. When it stops, stand still or ' + K('Shift'), 'Walk while it snores. When it stops, stand still or Dim'],
    beat: [K('Space') + ' or ' + K('E') + ' when the ring closes', 'Tap when the ring closes'], erupt: ['Run! Keep out of the red rings', 'Run! Keep out of the red rings'], off: [K('E') + ' put out the light', 'Tap Share to put out the light'],
    dark: [K('E') + ' talk. Follow the one light that still burns', 'Tap Share to talk. Follow the one light still burning'], birds: ['Stand perfectly still', 'Stand perfectly still'], draw: ['Walk from star to star', 'Walk from star to star'],
    song: [K('Space') + ' or ' + K('E') + ' when the ring closes. Misses are fine', 'Tap when the ring closes. Misses are fine'], dimout: ['Hold ' + K('Shift') + ' until your light is out', 'Hold Dim until your light is out'],
    beam: ['Stay inside the pool of light. It waits for you', 'Stay inside the pool of light. It waits for you'], fall: ['Steer with ' + K('W', 'A', 'S', 'D') + '. Every star sings', 'Steer with your left thumb. Every star sings'], worm: ['Run after its shining tail. Its front only bounces you off', 'Run after its shining tail. Its front only bounces you off'], parasol: ['Lean the umbrella with ' + K('W', 'A', 'S', 'D'), 'Lean the umbrella with your left thumb'], home: ['Walk slowly. If they stop, stay with them', 'Walk slowly. If they stop, stay with them'], bake: ['Take it out with ' + K('Space') + ' when it is golden', 'Tap when it is golden'], nuri: ['Lean with ' + K('W', 'A', 'S', 'D'), 'Lean with your left thumb'], tracks: ['Tap ' + K('Shift') + ' to dim. The tracks shine for a while', 'Tap the dim button. The tracks shine for a while'], claw: ['Drop the claw with ' + K('Space') + ' when the line turns green', 'Tap when the line turns green'], moonbed: ['Lean the moon with ' + K('W', 'A', 'S', 'D'), 'Lean the moon with your left thumb'], tower: ['Stand in the ring before the pancake lands', 'Stand in the ring before the pancake lands'], paint: ['Dip your feet in a pot, then run over the white', 'Dip your feet in a pot, then run over the white'], post: ['Touch a bubble to take it along', 'Touch a bubble to take it along'], prints: ['Follow. It waits for you', 'Follow. It waits for you'], slide: ['It slides by itself. Steer with ' + K('A', 'D') + ' and grab the coal', 'It slides by itself. Steer with your left thumb and grab the coal'], mail: ['Press ' + K('Space') + ' when a circle of light is right below', 'Tap Jump when a circle of light is right below'], thief: ['Run after it and catch it. A light pulse stops it', 'Run after it and catch it. A light pulse stops it'], moon: ['Run into the great lantern to roll it. Bowl the shadows over', 'Run into the great lantern to roll it. Bowl the shadows over'], roll: ['Get behind the snowball and walk into it', 'Get behind the snowball and walk into it'], order: ['Fetch what floats over the counter and bring it back', 'Fetch what floats over the counter and bring it back'],
    patrol: ['Reach the next bell before the bar runs out', 'Reach the next bell before the bar runs out'], flock: ['Hold ' + K('Space') + ' to glide through the rings. The birds follow', 'Hold Jump to glide through the rings. The birds follow'], jars: ['Take each jar from your family to the middle', 'Take each jar from your family to the middle'],
  },
  ko: {
    move: [K('W', 'A', 'S', 'D') + ' 이동 ' + K('마우스', '방향키') + ' 시점', '왼쪽 스틱으로 이동, 화면을 밀어 시점'], jump: [K('Space') + ' 점프', '점프 버튼'],
    use: [K('E') + ' 가까이 가서 누르기', '가까이 가서 나누기 버튼'], look: ['마름모 표시를 따라가세요 ' + K('H') + ' 그쪽 보기', '마름모 표시를 따라가세요. 목표를 누르면 그쪽을 봐요'], spring: ['버섯을 밟으면 높이 튀어 올라요', '버섯을 밟으면 높이 튀어 올라요'],
    glide: ['공중에서 ' + K('Space') + ' 꾹 눌러 활강', '공중에서 점프 버튼을 꾹 눌러 활강'], run: ['멈추지 말고 달리세요', '멈추지 말고 달리세요'], listen: ['음표가 떠오르는 곳을 찾아보세요', '음표가 떠오르는 곳을 찾아보세요'],
    draft: ['솟는 바람 속에서 ' + K('Space') + ' 꾹', '솟는 바람 속에서 점프 버튼을 꾹'], whale: [K('A', 'D') + ' 좌우로 피하기', '스틱으로 좌우로 피하기'], dim: [K('Shift') + ' 불을 낮추고 살금살금', '낮추기 버튼으로 살금살금'],
    pulse: [K('F') + ' 빛 파동', '파동 버튼으로 빛 파동'], mirror: [K('E') + ' 거울 돌리기', '나누기 버튼으로 거울 돌리기'], simon: [K('E') + ' 수정을 순서대로 울리기', '나누기 버튼으로 수정을 순서대로'],
    signal: ['막대가 차오르고 소리가 빨라지는 쪽으로 가세요', '막대가 차오르고 소리가 빨라지는 쪽으로 가세요'], tick: ['째깍 소리가 빨라지는 쪽으로', '째깍 소리가 빨라지는 쪽으로'],
    seek: ['집 뒤와 나무 사이를 둘러보세요', '집 뒤와 나무 사이를 둘러보세요'],
    cold: ['추위가 불빛을 갉아 먹어요. 모닥불 곁에서 녹이세요 ' + K('E') + ' 불붙이기', '추위가 불빛을 갉아 먹어요. 모닥불 곁에서 녹이세요'], ice: ['얼음 위에선 미끄러져요. 미리 방향을 트세요', '얼음 위에선 미끄러져요. 미리 방향을 트세요'], sled: ['모래 위를 미끄러져요. 미리 방향을 트세요', '모래 위를 미끄러져요. 미리 방향을 트세요'],
    carry: ['바람이 불면 ' + K('Shift') + ' 불씨 감싸기. 꺼지기 전에 다음 모닥불로', '바람이 불면 낮추기 버튼으로 감싸고, 꺼지기 전에 다음 모닥불로'], dash: [K('A', 'D') + ' 피하기 ' + K('Space') + ' 뛰기 ' + K('Shift') + ' 숙이기', '스틱으로 피하고, 점프로 뛰고, 낮추기로 숙이기'],
    storm: ['바람이 불면 바위 뒤로, 잦아들면 달리기', '바람이 불면 바위 뒤로, 잦아들면 달리기'], flip: ['뛸 때마다 발판이 바뀌어요. 다음 발판이 비어 있을 때 뛰세요', '뛸 때마다 발판이 바뀌어요. 다음 발판이 비어 있을 때 뛰세요'],
    woods: ['표지판의 말에 맞는 문으로 걸어 들어가세요', '표지판의 말에 맞는 문으로 걸어 들어가세요'], dance: ['불이 켜진 발판 위에 서 있으면 돼요', '불이 켜진 발판 위에 서 있으면 돼요'], guess: ['편지의 설명에 맞는 상대를 찾아 ' + K('E'), '편지의 설명에 맞는 상대를 찾아 나누기 버튼'],
    swim: [K('Space') + ' 꾹 위로 헤엄, 떼면 가라앉기', '점프 버튼 꾹 위로 헤엄, 떼면 가라앉기'], eye: ['눈이 뜨면 움직이지 마세요. 바위 뒤는 안전해요', '눈이 뜨면 움직이지 마세요. 바위 뒤는 안전해요'],
    lamps: [K('E') + ' 누르면 양옆 가로등도 함께 바뀌어요', '나누기 버튼. 양옆 가로등도 함께 바뀌어요'], rush: ['막대가 다 줄기 전에 다음 집으로', '막대가 다 줄기 전에 다음 집으로'], lift: ['오르내리는 발판은 때를 기다리세요. 빛나는 원에는 번개가 쳐요', '오르내리는 발판은 때를 기다리세요. 빛나는 원에는 번개가 쳐요'],
    static: [K('Space') + ' 물결 뛰어넘기. 바람이 잦아들 때 앞으로', '점프로 물결을 넘고, 바람이 잦아들 때 앞으로'], letters: ['편지에 다가가 받아 주세요', '편지에 다가가 받아 주세요'],
    siege: [K('F') + ' 그늘 쫓기 ' + K('E') + ' 꺼진 등불 켜기', '파동으로 쫓고, 나누기로 다시 켜기'], climb: ['발판은 곧 무너져요. 계속 위로!', '발판은 곧 무너져요. 계속 위로!'], heart: [K('F') + ' 눈물에 두 번 ' + K('Space') + ' 물결 뛰어넘기', '파동을 눈물에 두 번, 점프로 물결 넘기'],
    lens: [K('R') + ' 광선이 하는 일 바꿔 보기', '글자를 누르면 광선이 하는 일이 바뀌어요'], photo: [K('P') + ' 사진 찍기', '카메라를 누르면 사진 찍기'],
    catch: ['고리가 닫히는 곳에 서 있으세요', '고리가 닫히는 곳에 서 있으세요'], water: ['허공 말고 물을 보세요', '허공 말고 물을 보세요'], ghost: ['물에만 비쳐요. 피하거나 ' + K('F') + ' 빛 파동', '물에만 비쳐요. 피하거나 파동 버튼'],
    rest: [K('Z') + ' 앉아서 쉬기', '쉬기 버튼으로 앉기'], boat: [K('A', 'D') + ' 배 몰기. 연꽃을 스쳐 가세요', '스틱으로 배를 몰아 연꽃을 스쳐 가세요'], sheep: [K('E') + ' 쓰다듬고, 따라오게 천천히 걷기', '나누기로 쓰다듬고, 따라오게 천천히 걷기'],
    count: ['양이 울타리를 넘는 순간 ' + K('Space') + ' 또는 ' + K('E'), '양이 울타리를 넘는 순간 누르기'], glim: [K('Shift') + ' 꾹 불 낮추기. 어두워야 보이는 발판이 있어요', '낮추기 버튼. 어두워야 보이는 발판이 있어요'],
    stare: ['그 아이에게서 눈을 떼지 마세요', '그 아이에게서 눈을 떼지 마세요'], glass: ['거울 속과 견주어 보세요', '거울 속과 견주어 보세요'], hush: ['코 골 때 걷고, 멎으면 가만히 서거나 ' + K('Shift'), '코 골 때 걷고, 멎으면 가만히 서거나 낮추기'],
    beat: ['고리가 닫힐 때 ' + K('Space') + ' 또는 ' + K('E'), '고리가 닫힐 때 누르기'], erupt: ['달리세요! 붉은 고리는 피하기', '달리세요! 붉은 고리는 피하기'], off: [K('E') + ' 불 끄기', '나누기 버튼으로 불 끄기'],
    dark: [K('E') + ' 말 걸기. 아직 켜진 불 하나를 따라가세요', '나누기로 말 걸기. 아직 켜진 불 하나를 따라가세요'], birds: ['꼼짝 말고 서 있으세요', '꼼짝 말고 서 있으세요'], draw: ['별에서 별로 걸어가세요', '별에서 별로 걸어가세요'],
    song: ['고리가 닫힐 때 ' + K('Space') + ' 또는 ' + K('E') + ' 놓쳐도 노래는 이어져요', '고리가 닫힐 때 누르기. 놓쳐도 노래는 이어져요'], dimout: ['불이 꺼질 때까지 ' + K('Shift') + ' 꾹', '불이 꺼질 때까지 낮추기 버튼 꾹'],
    beam: ['빛 안에 머무세요. 빛은 기다려 줘요', '빛 안에 머무세요. 빛은 기다려 줘요'], fall: [K('W', 'A', 'S', 'D') + ' 움직이기. 별마다 노래가 나요', '왼손 스틱으로 움직이세요. 별마다 노래가 나요'], worm: ['반짝이는 꼬리를 쫓아가세요. 앞쪽은 튕겨 나가요', '반짝이는 꼬리를 쫓아가세요. 앞쪽은 튕겨 나가요'], parasol: [K('W', 'A', 'S', 'D') + '로 우산을 기울이세요', '왼손 스틱으로 우산을 기울이세요'], home: ['천천히 걸으세요. 멈추면 곁에 있어 주세요', '천천히 걸으세요. 멈추면 곁에 있어 주세요'], bake: ['노릇노릇할 때 ' + K('Space') + '로 꺼내기', '노릇노릇할 때 누르세요'], nuri: [K('W', 'A', 'S', 'D') + '로 몸을 기울이세요', '왼손 스틱으로 몸을 기울이세요'], tracks: [K('Shift') + '로 불을 낮추면 발자국이 잠시 빛나요', '낮추기를 누르면 발자국이 잠시 빛나요'], claw: ['선이 초록빛일 때 ' + K('Space') + '로 집게 내리기', '선이 초록빛일 때 누르세요'], moonbed: [K('W', 'A', 'S', 'D') + '로 달을 기울이세요', '왼손 스틱으로 달을 기울이세요'], tower: ['팬케이크가 떨어질 동그라미 안에 서세요', '팬케이크가 떨어질 동그라미 안에 서세요'], paint: ['물감 통을 밟고 하얀 곳을 뛰어다니세요', '물감 통을 밟고 하얀 곳을 뛰어다니세요'], post: ['방울에 닿으면 따라와요', '방울에 닿으면 따라와요'], prints: ['따라가세요. 멀어지면 기다려 줘요', '따라가세요. 멀어지면 기다려 줘요'], slide: ['저절로 미끄러져요. ' + K('A', 'D') + '로 방향을 틀어 석탄을 주우세요', '저절로 미끄러져요. 왼손 스틱으로 방향을 틀어 석탄을 주우세요'], mail: ['빛 동그라미가 바로 밑에 올 때 ' + K('Space') + ' 누르기', '빛 동그라미가 바로 밑에 올 때 점프 누르기'], thief: ['뒤쫓아 가서 붙잡으세요. 빛 파동을 맞으면 멈춰요', '뒤쫓아 가서 붙잡으세요. 빛 파동을 맞으면 멈춰요'], moon: ['달려가서 보름등을 미세요. 그림자는 그대로 밀어 버려요', '달려가서 보름등을 미세요. 그림자는 그대로 밀어 버려요'], roll: ['눈덩이 뒤로 가서 몸으로 미세요', '눈덩이 뒤로 가서 몸으로 미세요'], order: ['가운데 떠 있는 물건을 찾아 가져오세요', '가운데 떠 있는 물건을 찾아 가져오세요'],
    patrol: ['막대가 줄기 전에 다음 종까지 달리세요', '막대가 줄기 전에 다음 종까지 달리세요'], flock: ['공중에서 ' + K('Space') + ' 꾹, 고리를 지나면 새가 따라와요', '점프를 꾹 눌러 활강, 고리를 지나면 새가 따라와요'], jars: ['형제들에게서 병을 받아 가운데로 가져오세요', '형제들에게서 병을 받아 가운데로 가져오세요'],
  },
};
export const CREDITS = {
  en: [`Tori and the Dark Lighthouse\nPart One\n\nTori   T-07\nMongi   Cloud\nHana   Lighthouse keeper\nMorel, Button, Truffle, Oyster   Mushroom Village\nNuri   Sky whale\nand   T-01, T-02, T-03, T-04, T-05, T-06\n\nLight doesn't run out when you share it`,
    `Tori and the Dark Lighthouse\n\nTori   T-07\nDori   T-08\nMongi   Cloud\nHana   Lighthouse keeper\n\nClatter   Star Train\nWhitebrow, Pip   Star Station\nSift   The library where time stopped\nOld Jack, Hoo   Ghost village\nNuri, Onnuri   Sky and sea\nGranny Bolt   City in the rain\nMorel, Button, Truffle, Oyster   Mushroom Village\nand   eleven hundred letters\n\nLate is fine, as long as you arrive\n\nMade with   Rattle\n\nThank you for playing`,
    `Tori and the Dark Lighthouse\nPart Three\n\nTori   T-07\nDori   T-08\nMongi   Cloud\nHana   Lighthouse keeper\nNight   Night\n\nSpindle   Mirror Lake\nNod, Blink, Wink, Peep   Firefly Valley\nAnvil   The Snoring Mountain\nand   One, Two, Three, Four, Five, Six\n\nEven with the lights off, morning comes`,
    `Tori and the Dark Lighthouse\n\nTori   T-07\nDori   T-08\nMongi   Cloud\nHana   Lighthouse keeper\n\nOne   The first bell\nTwo   Warmth\nThree   Birdsong\nFour   A song\nFive   A color\nSix   Breakfast\n\nNight   Itself\nSun   Itself, loudly\nToast   Button\n\nThose who never meet\ncan still hand each other something\n\nMade with   Rattle\n\nThank you for playing`],
  ko: [`토리와 꺼진 등대\n1부\n\n토리   T-07\n몽이   구름\n하나   등대지기\n모람, 송이, 표고, 느타리   버섯마을\n누리   하늘고래\n그리고   T-01, T-02, T-03, T-04, T-05, T-06\n\n빛은 나눠도 줄지 않는다`,
    `토리와 꺼진 등대\n\n토리   T-07\n또리   T-08\n몽이   구름\n하나   등대지기\n\n덜컹   별열차\n하얀눈썹, 꽁이   별정거장\n사박   시간이 멈춘 도서관\n잭 영감, 후후   유령 마을\n누리, 온누리   하늘과 바다\n나사 할머니   비 내리는 도시\n모람, 송이, 표고, 느타리   버섯마을\n그리고   천백 통의 편지\n\n늦어도, 도착하기를\n\n만든 도구   Rattle\n\n플레이해 줘서 고마워요`,
    `토리와 꺼진 등대\n3부\n\n토리   T-07\n또리   T-08\n몽이   구름\n하나   등대지기\n밤   밤\n\n물레   거울호수\n소르르, 말똥이, 초롱이, 또랑이   반딧불 골짜기\n모루   코 고는 산\n그리고   첫째, 둘째, 셋째, 넷째, 다섯째, 여섯째\n\n꺼도, 아침은 온다`,
    `토리와 꺼진 등대\n\n토리   T-07\n또리   T-08\n몽이   구름\n하나   등대지기\n\n첫째   첫 종소리\n둘째   온기\n셋째   새소리\n넷째   노래\n다섯째   색\n여섯째   아침밥\n\n밤   밤\n해   해 (목소리 큼)\n탄 빵   송이\n\n만나지 못해도\n건네줄 수 있다\n\n만든 도구   Rattle\n\n플레이해 줘서 고마워요`],
};
// What has no Korean in it only needs its marks changed.
export const plainMarks = s => s.replace(/……|…/g, '...').replace(/[“”]/g, '"').replace(/[‘’]/g, "'").replace(/—/g, '-');
