/// 完全オリジナル 5ch ファミコン風メイン BGM（G メジャー／ミクソリディアン、2 小節イントロ + `$` + 12 小節ループ）。
pub const MAIN_BGM_MML: &str = "\
P1: t138 @2 @ec 1 @pan -16 v13 q6 o5 l16
P1: g8 b8 > d8 r8 < f8 a8 > c8 r8 | e8 d8 c8 < b8 a4 r8 d16 f#16 |
P1: $ @2 @ec 1 @vib 0 v13 q6 o5 l16
P1: g8 b8 > d8 e8 d8 < b8 g8 b8 | f8 a8 > c8 d8 c4 r8 < a8 |
P1: g8 e8 c8 e8 g8 a8 g8 e8 | d8 f#8 a8 > c8 < b8 a8 f#4 |
P1: g8 b8 > d8 f#8 g8 e8 d8 < b8 | a8 > c8 e8 d8 c4 r8 < a8 |
P1: b8 g8 e8 g8 b8 > d8 c8 < b8 | a4 f#8 a8 > d4 r8 < d16 f#16 |
P1: e8 g8 > c8 < b8 a8 g8 e8 c8 | d8 g8 b8 > c8 d4 < b8 g8 |
P1: a8 > c8 e8 c8 < b8 a8 g8 e8 | d8 f#8 a8 > c8 d8 < a8 f#8 d8

P2: @0 @ec 1 @pan 22 v9 q5 o4 l8
P2: r b r > d < r a r > c | o4 r g r g f#4 r f#16 a16 |
P2: $ @1 @ec 1 @arp 0 v9 q5 o4 l8
P2: @arp 4,7 r g r g r g r g | @arp 4,7 r f r f r f r f |
P2: @arp 4,7 r e r e r e r e | @arp 4,10 r f# r f# @arp 0 a f# d c |
P2: @arp 4,7 r g r g r g r g | @arp 4,7 r f r f r f r f |
P2: @arp 3,7 r e r e r e r e | @arp 4,10 r d r d @arp 0 f# a > c < a |
P2: @arp 4,7 o4 r c r c r c r c | @arp 4,7 r d r d r d r d |
P2: @arp 3,7 r c r c r c r c | @arp 4,10 r f# r f# @arp 0 d f# a r

TRI: @pan 0 v14 q7 o3 l8
TRI: g r > g < g f r > f < f | o3 e r d c d4 r d |
TRI: $ v14 q7 o3 l8
TRI: o3 g > g < g r d e f f# | o3 f > f < f r c d e- e |
TRI: o3 c > c < c r e f f# g | o3 d > d < d r f# e d c |
TRI: o3 g > g < g r d e f f# | o3 f > f < f r c d e- e |
TRI: o3 e > e < e r b > c c# d | o3 d > d < d r a > c < a f# |
TRI: o3 c > c < c r g a b > c | o3 b < b > b r g d < b g |
TRI: o3 a > a < a r e f f# g | o3 d > d < d r a > c < f# d

NOISE: @nm 0 @pan 14 v10 l16
NOISE: @env 1 n3 r n3 n3 @env 4 n8 r @env 1 n3 r n3 r n3 n3 @env 4 n8 r @env 3 n4 r |
NOISE: @env 1 n3 r n3 r @env 4 n8 r @env 1 n3 r @env 4 n8 r @env 3 n9 r @env 4 n10 n10 n11 r |
NOISE: $ @nm 0 v10 l16
NOISE: [ @env 1 n3 r n2 n3 @env 4 n8 r @env 1 n3 n3 n2 r @env 3 n4 r @env 4 n8 r @env 1 n3 n2 ]11
NOISE: @env 4 n8 r n8 r n8 r @env 3 n5 r @env 4 n7 r n8 n9 n10 n11 r n11

DPCM: @pan -10 v13 l8
DPCM: @dpcm 0,64 n14 r @dpcm 1,64 n14 r @dpcm 0,64 n14 n14 @dpcm 1,64 n14 r |
DPCM: @dpcm 0,64 n14 r @dpcm 1,64 n14 r @dpcm 2,64 n15 n14 n13 n12 |
DPCM: $ v13 l8
DPCM: [ @dpcm 0,64 n14 r @dpcm 1,64 n14 r @dpcm 0,64 n14 n14 @dpcm 1,64 n14 r ]11
DPCM: @dpcm 0,64 n14 n14 @dpcm 1,64 n14 r @dpcm 2,64 n15 n14 n13 n12";

/// 完全オリジナル 盤面完全制覇ファンファーレ（D メジャー、2 小節・ワンショット再生）。
pub const VICTORY_JINGLE_MML: &str = "\
P1: t144 @2 @ec 1 @pan -14 v14 q7 o5 l16 d f# a > d < a8 > d8 f#8 d8 a4 | @vib 12,18,22 g8 f#8 e8 f#8 d2
P2: @1 @ec 1 @pan 20 v10 q6 o4 l16 f# a > d f# < d8 f#8 a8 f#8 > d4 | o4 @arp 4,7 < b4 > c#4 < a2
TRI: @pan 0 v14 q7 o3 l8 d a > d < a d a > d < a | o3 g d a e d2
NOISE: @nm 0 @pan 12 v10 l16 @env 1 n3 n3 n3 n3 @env 4 n8 r @env 1 n3 n3 @env 4 n8 r @env 3 n4 r @env 4 n8 n9 n10 n11 | @env 4 n8,8 @env 1 n3,16 n3,16 @env 4 n8,8 n9,8 @env 8 n4,2
DPCM: @pan -8 v13 l8 @dpcm 0,64 n14 r @dpcm 1,64 n14 @dpcm 0,64 n14 n14 r @dpcm 2,64 n15 n13 | @dpcm 0,64 n14 r @dpcm 1,64 n14 r @dpcm 0,64 n14,2";

/// 完全オリジナル ゲームオーバージングル（2 小節・コミカル下降カデンツ・ワンショット再生）。
pub const GAME_OVER_JINGLE_MML: &str = "\
P1: t176 @1 @ec 1 @pan -14 v12 q6 o5 l8 @slide -3 d c# c < b b- a a- g | @slide 0 @vib 10,20,28 f# g e c d2
P2: @0 @ec 1 @pan 18 v9 q6 o4 l8 f# f e e- d c# c < b | o4 a b g e f#2
TRI: @pan 0 v13 q7 o3 l8 d r c r < b r b- r | o3 a r g r d2
NOISE: @nm 0 @pan 10 v10 l8 @env 4 n9 r n10 r n11 r n12 r | @env 3 n13 r n14 r @env 10 n15,2
DPCM: @pan -8 v12 l8 @dpcm 2,64 n15 r n13 r n11 r n9 r | @dpcm 0,64 n12 r n10 r n7,2";
