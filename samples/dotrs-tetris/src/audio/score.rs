/// 完全オリジナル 5ch ファミコン風メイン BGM（2 小節イントロ + `$` + 16 小節 A/B ループ）。
pub const MAIN_BGM_MML: &str = "\
P1: t146 @1 @ec 1 @pan -18 v13 q6 o5 l16
P1: c r d e- g8 f e- d r f a- > c8 < b a | g8 > d8 < b8 g8 > d4 r8 < g16 b16 |
P1: $ @1 @ec 1 @vib 0 v13 q6 o5 l16
P1: c8 g8 e-8 c8 d e- f e- d8 c8 | f8 > c8 < a-8 f8 g a- b- a- g8 f8 |
P1: d8 f8 b-8 > d8 c < b- a b- > c8 < b-8 | q7 g4 & g8 f16 e-16 q6 g8 b-8 g8 e-8 |
P1: a-8 > c8 e-8 c8 < b- > c d- c < b-8 a-8 | f8 a-8 > d8 < a-8 g a- b- a- g8 f8 |
P1: d8 g8 b8 > d8 e- d c < b > d8 < g8 | q7 c4 r8 d16 e-16 q6 d8 g8 b8 r8 |
P1: @2 @vib 18,24,20 v13 q7 o5 l16
P1: e-4 c8 e-8 a-4 g8 e-8 | g4 e-8 g8 b-4 g8 e-8 |
P1: q6 f8 a-8 > c8 < a-8 f8 a-8 > c8 d8 | q7 o6 e-4 c8 < g8 > c4 < g8 e-8 |
P1: q6 o5 a-8 g8 a-8 > c8 e-8 d8 c8 < a-8 | f8 e8 f8 a-8 > c8 < b-8 a-8 f8 |
P1: q7 g4 > c4 < b4 g8 f8 | q6 d8 g8 b8 > d8 r4 < g16 a16 b16 > d16

P2: @0 @ec 1 @pan 22 v9 q5 o4 l16
P2: g r b > c e-8 d c < b r > d f a-8 g f | o4 b8 > g8 d8 < b8 > g4 r8 < b16 > d16 |
P2: $ @0 @ec 1 @arp 0 v9 q5 o4 l16
P2: @arp 3,7 r8 c8 r8 c8 r8 c8 r8 c8 | @arp 3,7 r8 f8 r8 f8 r8 f8 r8 f8 |
P2: @arp 4,7 r8 d8 r8 d8 r8 f8 r8 d8 | @arp 4,7 r8 e-8 r8 e-8 @arp 0 g8 e-8 b-8 g8 |
P2: @arp 4,7 r8 a-8 r8 a-8 r8 a-8 r8 e-8 | @arp 3,6 r8 f8 r8 f8 r8 d8 r8 f8 |
P2: @arp 4,7 r8 g8 r8 g8 @arp 0 b8 g8 > d8 < b8 | @arp 0 o4 e-4 r8 f16 g16 g8 b8 > d8 r8 |
P2: @1 @arp 0 v9 q6 o4 l8
P2: o4 c e- a- e- c e- a- c | o3 b- > e- g e- < b- > e- g < b- |
P2: o4 c f a- f c f a- > c | o4 c e- g e- c e- g c |
P2: o4 c e- a- e- c e- a- e- | o4 c f a- f c f a- c |
P2: o4 d g > c < g d g b d | o4 l16 g8 b8 > d8 g8 r4 < d16 f16 g16 b16

TRI: @pan 0 v14 q7 o3 l8
TRI: c > c < g > g < f > f < d > d | o3 g > d < g d g4 r8 g8 |
TRI: $ v14 q7 o3 l8
TRI: o3 c > c < g > c < c > c < g e- | o3 f > f < c > f < f > f < c f |
TRI: o2 b- > b- < f > b- < b- > b- < f b- | o3 e- > e- < < b- > > e- < e- > e- < g b- |
TRI: o2 a- > a- < e- > a- < a- > a- c e- | o3 d > d < < a- > > d < f > f < c f |
TRI: o2 g > g < d > g < g > g < b > d | o3 c g > c r < g d < b g |
TRI: o2 a- > e- a- e- < a- > e- a- e- | o3 e- b- > e- < b- e- b- g e- |
TRI: o3 f > c f c < f > c < a- f | o3 c g > c < g c g e- c |
TRI: o2 a- > e- a- e- < a- > e- a- g | o3 f > c f c < f > c < a- f |
TRI: o2 g > d g d < g > d g f | o2 g > d g > d r4 < < g b

NOISE: @nm 0 @pan 12 v10 l16
NOISE: @env 1 n3 r n3 n3 @env 4 n8 r @env 1 n3 r n3 r n3 n3 @env 4 n8 @env 1 n3 @env 3 n4 r |
NOISE: @env 1 n3 r n3 r @env 4 n8 r @env 1 n3 r @env 4 n8 r r8 n8 n8 n9 n10 |
NOISE: $ @nm 0 v10 l16
NOISE: [ @env 1 n3 r n3 n3 @env 4 n8 r @env 1 n3 n3 n3 r @env 3 n4 r @env 4 n8 r @env 1 n3 n3 ]7
NOISE: @env 4 n8 r r8 @env 1 n3 n3 @env 4 n8 r n8 r n9 r n10 n10 r8 |
NOISE: [ @env 1 n2 n3 n2 n3 @env 4 n8 n3 @env 1 n2 n3 n2 n3 @env 3 n4 n3 @env 4 n8 n3 @env 1 n2 n3 ]7
NOISE: @env 4 n8 r n8 r n8 r @env 3 n5 r r4 @env 4 n7 n8 n9 n10

DPCM: @pan -10 v13 l8
DPCM: @dpcm 0,64 n14 r @dpcm 1,64 n14 r @dpcm 0,64 n14 r @dpcm 1,64 n14 r |
DPCM: @dpcm 0,64 n14 @dpcm 0,64 n14 @dpcm 1,64 n14 r @dpcm 2,64 n15 r @dpcm 2,64 n13 n12 |
DPCM: $ v13 l8
DPCM: [ @dpcm 0,64 n14 r @dpcm 1,64 n14 r @dpcm 0,64 n14 n14 @dpcm 1,64 n14 r ]7
DPCM: @dpcm 0,64 n14 r r4 @dpcm 2,64 n15 n14 @dpcm 1,64 n14 r |
DPCM: [ @dpcm 0,64 n14 r @dpcm 1,64 n14 @dpcm 0,64 n14 r n14 @dpcm 1,64 n14 r ]7
DPCM: @dpcm 0,64 n14 @dpcm 1,64 n14 @dpcm 0,64 n14 @dpcm 1,64 n14 r4 @dpcm 2,64 n15 n13";

/// 完全オリジナル Sprint 勝利ファンファーレ（3 小節・ワンショット再生）。
pub const VICTORY_JINGLE_MML: &str = "\
P1: t160 @2 @ec 1 @pan -15 v14 q7 o5 l16 c e g > c < g8 > c8 e8 c8 g4 | o5 a-8 > c8 e-4 < b-8 > d8 f4 | @vib 12,20,22 o6 e8 d8 c4 & c2
P2: @1 @ec 1 @pan 20 v10 q6 o4 l16 e g > c e < c8 e8 g8 e8 > c4 | o4 @arp 4,7 a-4 > c4 < b-4 > d4 | @arp 0 @vib 12,20,18 o5 g8 f8 e4 & e2
TRI: @pan 0 v14 q7 o3 l8 c g > c < g c g > c < g | o2 a- > e- a- < a- b- > f b- < b- | o3 c g > d g c2
NOISE: @nm 0 @pan 10 v10 l16 @env 1 n3 n3 n3 n3 @env 4 n8 r @env 1 n3 n3 @env 4 n8 r @env 3 n4 r @env 4 n8 n8 n9 n10 | [ @env 1 n3 r n3 n3 @env 4 n8 r @env 3 n4 r ]2 | @env 4 n8,8 @env 1 n3,16 n3,16 @env 8 n4,2.
DPCM: @pan -8 v13 l8 @dpcm 0,64 n14 r @dpcm 1,64 n14 @dpcm 0,64 n14 r n14 @dpcm 2,64 n15 n13 | @dpcm 0,64 n14 r @dpcm 1,64 n14 r @dpcm 0,64 n14 n14 @dpcm 1,64 n14 r | @dpcm 2,64 n15 n13 @dpcm 0,64 n14 r r2";

/// 完全オリジナル TopOut ゲームオーバージングル（2 小節・ワンショット再生）。
pub const TOPOUT_JINGLE_MML: &str = "\
P1: t116 @1 @ec 1 @pan -15 v12 q6 o5 l8 e- d c < b- a- g f e- | @vib 16,28,25 o4 d g f d c2
P2: @0 @ec 1 @pan 18 v9 q6 o4 l8 g f e- d c < b- a- g | @vib 16,28,20 o3 f b a- f e-2
TRI: @pan 0 v13 q7 o3 l8 c < b- a- g f e- d c | o2 g > d < b g c2
NOISE: @nm 0 @pan 8 v10 l8 @env 4 n9 n10 n10 n11 n11 n12 n12 n13 | @env 3 n13 r n14 r @env 10 n15,2
DPCM: @pan -8 v12 l8 @dpcm 2,64 n14 r n12 r n10 r n9 r | @dpcm 0,64 n10 r n8 r n6,2";
