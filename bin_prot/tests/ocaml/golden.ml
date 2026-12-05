open Bin_prot.Std

type side =
  | Buy
  | Sell
[@@deriving bin_io]

type fill =
  { px : int64
  ; qty : int64
  ; side : side
  ; venue : string
  }
[@@deriving bin_io]

type event =
  | Fill of int64 * string
  | Cancel of { id : int64 }
  | Heartbeat
[@@deriving bin_io]

type pair = int64 * string [@@deriving bin_io]
type wide = V0 | V1 | V2 | V3 | V4 | V5 | V6 | V7 | V8 | V9 | V10 | V11 | V12 | V13 | V14 | V15 | V16 | V17 | V18 | V19 | V20 | V21 | V22 | V23 | V24 | V25 | V26 | V27 | V28 | V29 | V30 | V31 | V32 | V33 | V34 | V35 | V36 | V37 | V38 | V39 | V40 | V41 | V42 | V43 | V44 | V45 | V46 | V47 | V48 | V49 | V50 | V51 | V52 | V53 | V54 | V55 | V56 | V57 | V58 | V59 | V60 | V61 | V62 | V63 | V64 | V65 | V66 | V67 | V68 | V69 | V70 | V71 | V72 | V73 | V74 | V75 | V76 | V77 | V78 | V79 | V80 | V81 | V82 | V83 | V84 | V85 | V86 | V87 | V88 | V89 | V90 | V91 | V92 | V93 | V94 | V95 | V96 | V97 | V98 | V99 | V100 | V101 | V102 | V103 | V104 | V105 | V106 | V107 | V108 | V109 | V110 | V111 | V112 | V113 | V114 | V115 | V116 | V117 | V118 | V119 | V120 | V121 | V122 | V123 | V124 | V125 | V126 | V127 | V128 | V129 | V130 | V131 | V132 | V133 | V134 | V135 | V136 | V137 | V138 | V139 | V140 | V141 | V142 | V143 | V144 | V145 | V146 | V147 | V148 | V149 | V150 | V151 | V152 | V153 | V154 | V155 | V156 | V157 | V158 | V159 | V160 | V161 | V162 | V163 | V164 | V165 | V166 | V167 | V168 | V169 | V170 | V171 | V172 | V173 | V174 | V175 | V176 | V177 | V178 | V179 | V180 | V181 | V182 | V183 | V184 | V185 | V186 | V187 | V188 | V189 | V190 | V191 | V192 | V193 | V194 | V195 | V196 | V197 | V198 | V199 | V200 | V201 | V202 | V203 | V204 | V205 | V206 | V207 | V208 | V209 | V210 | V211 | V212 | V213 | V214 | V215 | V216 | V217 | V218 | V219 | V220 | V221 | V222 | V223 | V224 | V225 | V226 | V227 | V228 | V229 | V230 | V231 | V232 | V233 | V234 | V235 | V236 | V237 | V238 | V239 | V240 | V241 | V242 | V243 | V244 | V245 | V246 | V247 | V248 | V249 | V250 | V251 | V252 | V253 | V254 | V255 | V256 | V257 | V258 | V259 | V260 | V261 | V262 | V263 | V264 | V265 | V266 | V267 | V268 | V269 | V270 | V271 | V272 | V273 | V274 | V275 | V276 | V277 | V278 | V279 | V280 | V281 | V282 | V283 | V284 | V285 | V286 | V287 | V288 | V289 | V290 | V291 | V292 | V293 | V294 | V295 | V296 | V297 | V298 | V299 [@@deriving bin_io]

type 'a quote = { q : 'a } [@@deriving bin_io]
type holder = { a : int64 quote; b : string quote } [@@deriving bin_io]
type tree = Leaf of int64 | Node of tree * tree [@@deriving bin_io]
type 'a btree = BLeaf of 'a | BNode of 'a btree * 'a btree [@@deriving bin_io]
type ping = Ping of pong option and pong = Pong of ping array [@@deriving bin_io]
type id = int64 [@@deriving bin_io]
type px = int64 [@@deriving bin_shape ~annotate:"px", bin_write, bin_read]
type atree = ALeaf | ANode of atree * atree [@@deriving bin_shape ~annotate:"atree", bin_write, bin_read]
type wrapped = int64 * wnode and wnode = WLeaf | WNode of wrapped [@@deriving bin_io]
type rlist = { head : int64; tail : rlist option } [@@deriving bin_io]
type forest = { left : tree; right : tree } [@@deriving bin_io]
type wr = int64 * wrec and wrec = { w : wr option } [@@deriving bin_io]
type qtree = QLeaf | QNode of qtree quote [@@deriving bin_io]
type nest = nest array [@@deriving bin_io]
type pv = [ `B of int | `A ] [@@deriving bin_io]
type pr = [ `Leaf | `Node of pr * pr ] [@@deriving bin_io]
type never = | [@@deriving bin_shape]

let hex b = String.concat "" (List.init (Bigarray.Array1.dim b) (fun i -> Printf.sprintf "%02x" (Char.code b.{i})))
let emit name w v = Printf.printf "%s %s\n" name (hex (Bin_prot.Utils.bin_dump w v))

let () =
  List.iter
    (fun n -> emit (Printf.sprintf "int64 %Ld" n) bin_writer_int64 n)
    [ 0L; 1L; 127L; 128L; 255L; 256L; 32767L; 32768L; 65535L; 65536L
    ; 2147483647L; 2147483648L; -1L; -128L; -129L; -32768L; -32769L
    ; -2147483648L; -2147483649L; Int64.min_int; Int64.max_int ];
  List.iter
    (fun n -> emit (Printf.sprintf "nat0 %d" n) Bin_prot.Type_class.bin_writer_nat0 (Bin_prot.Nat0.of_int n))
    [ 0; 127; 128; 65535; 65536; 4294967295; 4294967296 ];
  List.iter
    (fun (name, bits) -> emit ("float " ^ name) bin_writer_float (Int64.float_of_bits bits))
    [ "0", 0L; "-0", Int64.min_int; "1.5", 0x3FF8000000000000L; "inf", 0x7FF0000000000000L
    ; "-inf", 0xFFF0000000000000L; "nan", 0x7FF8000000000000L ];
  emit "bool false" bin_writer_bool false;
  emit "bool true" bin_writer_bool true;
  emit "unit" bin_writer_unit ();
  emit "string empty" bin_writer_string "";
  emit "string IEX" bin_writer_string "IEX";
  emit "string 200" bin_writer_string (String.make 200 'x');
  emit "bytes 00ff" bin_writer_bytes (Bytes.of_string "\x00\xff");
  emit "option none" (bin_writer_option bin_writer_int64) None;
  emit "option some 5" (bin_writer_option bin_writer_int64) (Some 5L);
  emit "list empty" (bin_writer_list bin_writer_int64) [];
  emit "list 1 2 300" (bin_writer_list bin_writer_int64) [ 1L; 2L; 300L ];
  emit "array 1 2 300" (bin_writer_array bin_writer_int64) [| 1L; 2L; 300L |];
  emit "pair" bin_writer_pair (-7L, "BTC");
  emit "fill" bin_writer_fill { px = 101250000000L; qty = 3L; side = Sell; venue = "IEX" };
  emit "event fill" bin_writer_event (Fill (42L, "XOM"));
  emit "event cancel" bin_writer_event (Cancel { id = 300L });
  emit "event heartbeat" bin_writer_event Heartbeat;
  emit "wide 0" bin_writer_wide V0;
  emit "wide 255" bin_writer_wide V255;
  emit "wide 256" bin_writer_wide V256;
  emit "wide 299" bin_writer_wide V299;
  Printf.printf "shape unit %s\n" [%bin_digest: unit];
  Printf.printf "shape bool %s\n" [%bin_digest: bool];
  Printf.printf "shape int %s\n" [%bin_digest: int];
  Printf.printf "shape int32 %s\n" [%bin_digest: int32];
  Printf.printf "shape int64 %s\n" [%bin_digest: int64];
  Printf.printf "shape nat0 %s\n" (Bin_prot.Shape.eval_to_digest_string Bin_prot.Shape.bin_shape_nat0);
  Printf.printf "shape float %s\n" [%bin_digest: float];
  Printf.printf "shape string %s\n" [%bin_digest: string];
  Printf.printf "shape bytes %s\n" [%bin_digest: bytes];
  Printf.printf "shape option %s\n" [%bin_digest: int64 option];
  Printf.printf "shape array %s\n" [%bin_digest: int64 array];
  Printf.printf "shape pair %s\n" [%bin_digest: pair];
  Printf.printf "shape side %s\n" [%bin_digest: side];
  Printf.printf "shape fill %s\n" [%bin_digest: fill];
  Printf.printf "shape event %s\n" [%bin_digest: event];
  Printf.printf "shape quote %s\n" [%bin_digest: string quote];
  Printf.printf "shape holder %s\n" [%bin_digest: holder];
  Printf.printf "shape tree %s\n" [%bin_digest: tree];
  Printf.printf "shape btree %s\n" [%bin_digest: string btree];
  Printf.printf "shape ping %s\n" [%bin_digest: ping];
  Printf.printf "shape id %s\n" [%bin_digest: id];
  Printf.printf "shape px %s\n" [%bin_digest: px];
  Printf.printf "shape atree %s\n" [%bin_digest: atree];
  Printf.printf "shape wrapped %s\n" [%bin_digest: wrapped];
  Printf.printf "shape rlist %s\n" [%bin_digest: rlist];
  Printf.printf "shape forest %s\n" [%bin_digest: forest];
  Printf.printf "shape wr %s\n" [%bin_digest: wr];
  Printf.printf "shape qtree %s\n" [%bin_digest: qtree];
  Printf.printf "shape nest %s\n" [%bin_digest: nest];
  Printf.printf "shape pv %s\n" [%bin_digest: pv];
  Printf.printf "shape pr %s\n" [%bin_digest: pr];
  Printf.printf "shape never %s\n" [%bin_digest: never];
  Printf.printf "frame fill %s\n"
    (hex (Bin_prot.Utils.bin_dump ~header:true bin_writer_fill
       { px = 101250000000L; qty = 3L; side = Sell; venue = "IEX" }))
