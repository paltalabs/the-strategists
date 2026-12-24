| Time (UTC) | Step | Result | Transaction |
|---|---|---|---|
| 2026-12-24 12:40 | **Period 1: both users deposit XLM and TUSDC** | `-` |  |
| 2026-12-24 12:40 | Mint 5000 TUSDC to ts-alice | `` | [593f9115…](https://stellar.expert/explorer/testnet/tx/593f91151b308c22d57a8cf4e29bc5c366f6a66ec3d4c6f0e0d87cd4e3044c08) |
| 2026-12-24 12:40 | Mint 3000 TUSDC to ts-bob | `` | [9e83a7b1…](https://stellar.expert/explorer/testnet/tx/9e83a7b1480b0097a45ddadc3b73170d31f6d293c9342e47dcee6f32ee5b0a80) |
| 2026-12-24 12:40 | ts-alice deposits 5000 TUSDC into the usdc vault | `[["50000000000"],"50000000000",null]` | [21ee84df…](https://stellar.expert/explorer/testnet/tx/21ee84dff36509262fa1793cee9557cd02331267d68cd37158ce7e57be0d01d8) |
| 2026-12-24 12:40 | ts-bob deposits 3000 TUSDC into the usdc vault | `[["30000000000"],"30000000000",null]` | [2cb1116f…](https://stellar.expert/explorer/testnet/tx/2cb1116f76577e7e1b7425f2c4f9842f8be930f4c63d48001cb26a6a56ef5682) |
| 2026-12-24 12:40 | ts-alice deposits 600 XLM into the xlm vault | `[["6000000000"],"6000000000",null]` | [218b446c…](https://stellar.expert/explorer/testnet/tx/218b446c6ee7d6f55473744871aa036587c694034d7a0905d13c143cc6cff2f5) |
| 2026-12-24 12:41 | ts-bob deposits 400 XLM into the xlm vault | `[["4000000000"],"4000000000",null]` | [a8b528f1…](https://stellar.expert/explorer/testnet/tx/a8b528f15235ea97842d516f1e1d35e6e7a58cda172ca347047f5f3dc793c58d) |
| 2026-12-24 12:41 | Vault manager moves 8000 TUSDC into the usdc strategy | `null` | [cd7e1e76…](https://stellar.expert/explorer/testnet/tx/cd7e1e76011046ac69b413e588adc89427da11d4efebbaa1b18a239a065eb40c) |
| 2026-12-24 12:41 | Vault manager moves 1000 XLM into the xlm strategy | `null` | [9e7f3b1b…](https://stellar.expert/explorer/testnet/tx/9e7f3b1b62bb0af9fc736253ea9526433256fcdd0ba29260009cb36db0031cca) |
| 2026-12-24 12:41 | Trader brings the xlm pool back to the feed price | `"233929003"` | [4c8f93c3…](https://stellar.expert/explorer/testnet/tx/4c8f93c32198e9107f23603f0a16af81625f57310880fd6ee5d0937c0fdcf7f7) |
| 2026-12-24 12:41 | Keeper swaps to the pool ratio and provides liquidity with 4000 TUSDC (usdc) | `"39978298796"` | [039135ac…](https://stellar.expert/explorer/testnet/tx/039135ac3c55f7e172be4f136b3e419bb376445b25c7d0d67dc97f4816d3171a) |
| 2026-12-24 12:42 | Keeper swaps to the pool ratio and provides liquidity with 4000 TUSDC (usdc) | `"39977786095"` | [71df41e6…](https://stellar.expert/explorer/testnet/tx/71df41e61b5a827002d4cecab3588cfbbae630efd3e595b5dec281fb64f24952) |
| 2026-12-24 12:42 | Keeper swaps to the pool ratio and provides liquidity with 500 XLM (xlm) | `"851528182"` | [b9185d73…](https://stellar.expert/explorer/testnet/tx/b9185d73321b2759938fa28312edf895a5d4cb949f8aea6fb23c11420b294db3) |
| 2026-12-24 12:42 | Trader brings the xlm pool back to the feed price | `"2498931368"` | [d2cbbea3…](https://stellar.expert/explorer/testnet/tx/d2cbbea37e0c88bd6dfbf356c69c0da76de0098b684251bd3b5f125b9b3af1ca) |
| 2026-12-24 12:42 | Keeper swaps to the pool ratio and provides liquidity with 500 XLM (xlm) | `"851525901"` | [4b7d368f…](https://stellar.expert/explorer/testnet/tx/4b7d368f2b72ead180ff53fa16cfd503aff827fd0b282b7cc34404219b6434c6) |
| 2026-12-24 12:42 | Books of the usdc strategy | `emissions=0 fees=0 idle=0 lp=79956084891 lp_value=79898175949 nav=79658481421 total_shares=80000000000000000` | read only |
| 2026-12-24 12:42 | Books of the xlm strategy | `emissions=0 fees=23114 idle=46474 lp=1703054083 lp_value=9954062058 nav=9804797601 total_shares=10000000000000000` | read only |
| 2026-12-24 12:42 | REFUSED: ts-alice withdraws straight from the usdc vault, without the cooldown | `Error(Contract, #142)` | read only |
| 2026-12-24 12:42 | REFUSED: ts-alice withdraws straight from the xlm vault, without the cooldown | `Error(Contract, #142)` | read only |
| 2026-12-24 12:42 | **Trading: every swap pays a fee to the pool** | `-` |  |
| 2026-12-24 12:43 | Trader swaps 40000 TUSDC into the usdc pool (1/15) | `"398902033880"` | [ae3ee8ab…](https://stellar.expert/explorer/testnet/tx/ae3ee8abee6b45b9ff541cc1db89388067de7f6fc38507045b3530edbb76cc13) |
| 2026-12-24 12:43 | Trader swaps back (1/15) | `"399201353298"` | [f556da23…](https://stellar.expert/explorer/testnet/tx/f556da23aee76327e00c9a8ed57f84920d2a668953f44a134e14928f77ba3b79) |
| 2026-12-24 12:43 | Trader swaps 40000 TUSDC into the usdc pool (2/15) | `"398899607840"` | [9d7ab823…](https://stellar.expert/explorer/testnet/tx/9d7ab823ccf398dddb9ea654312a62ec4399f58cd3e30d31ba342b8ab5ec561d) |
| 2026-12-24 12:43 | Trader swaps back (2/15) | `"399201356066"` | [3fee094d…](https://stellar.expert/explorer/testnet/tx/3fee094dfb85a89732d420f59237d100f4cbd214c951e3d3ed9af6c529686ce8) |
| 2026-12-24 12:43 | Trader swaps 40000 TUSDC into the usdc pool (3/15) | `"398897171904"` | [68c15a9d…](https://stellar.expert/explorer/testnet/tx/68c15a9dbcb12452d4ba70d9e52f5f3ae003e29dbdfdec3aecc67d3bf1e0c622) |
| 2026-12-24 12:43 | Trader swaps back (3/15) | `"399201358848"` | [942b39a8…](https://stellar.expert/explorer/testnet/tx/942b39a80949ab6d918578f3d99ad4e8be0a7f4a015a5ad21abc2b6b7c88cab9) |
| 2026-12-24 12:44 | Trader swaps 40000 TUSDC into the usdc pool (4/15) | `"398894726011"` | [87804b26…](https://stellar.expert/explorer/testnet/tx/87804b2625e020f21e0e544f04b45997988295f04cab1818c0adf5e4673dced1) |
| 2026-12-24 12:44 | Trader swaps back (4/15) | `"399201361641"` | [2e5838eb…](https://stellar.expert/explorer/testnet/tx/2e5838eb2f08a049451b69e84635a98366640af33f983ad2fc0dfe2863d71f2e) |
| 2026-12-24 12:44 | Trader swaps 40000 TUSDC into the usdc pool (5/15) | `"398892270106"` | [4a9f4495…](https://stellar.expert/explorer/testnet/tx/4a9f44958008f94e8c2fa48b126912a69ab542bb1596dfaf86dbd295a02cc8a2) |
| 2026-12-24 12:44 | Trader swaps back (5/15) | `"399201364451"` | [0c5e9f00…](https://stellar.expert/explorer/testnet/tx/0c5e9f0000f8c756a6f1f515327ebf96f39e5cc0ccba3ab68d1eff3694494bc5) |
| 2026-12-24 12:44 | Trader swaps 40000 TUSDC into the usdc pool (6/15) | `"398889804125"` | [2aa523d6…](https://stellar.expert/explorer/testnet/tx/2aa523d6b4a7f941628241acda6681e7e20c3c57ffa04a4f7f39b8674e7b5b14) |
| 2026-12-24 12:44 | Trader swaps back (6/15) | `"399201367272"` | [6afd6145…](https://stellar.expert/explorer/testnet/tx/6afd614592a184e18bbd2cabe14c69b6742abf7c051e041d4e122d486993430a) |
| 2026-12-24 12:45 | Trader swaps 40000 TUSDC into the usdc pool (7/15) | `"398887328009"` | [2b7f139a…](https://stellar.expert/explorer/testnet/tx/2b7f139a96fecf6da265e844f3e926cfe75323d12ba0a372e4f781f4da14d9ba) |
| 2026-12-24 12:45 | Trader swaps back (7/15) | `"399201370107"` | [d1927109…](https://stellar.expert/explorer/testnet/tx/d1927109adc3c78923fbeb9cb76d882490c75d4d6a969a9f25830d93c0cffe38) |
| 2026-12-24 12:45 | Trader swaps 40000 TUSDC into the usdc pool (8/15) | `"398884841697"` | [7e83e5e2…](https://stellar.expert/explorer/testnet/tx/7e83e5e26df639996933bab50fa7289d881bb63a37a600221b03f6c09178b9d4) |
| 2026-12-24 12:45 | Trader swaps back (8/15) | `"399201372955"` | [82d76967…](https://stellar.expert/explorer/testnet/tx/82d76967381c9da5bdfe2e15e02e1009bf914b1ca31a1a8f74d05411cc3918f4) |
| 2026-12-24 12:45 | Trader swaps 40000 TUSDC into the usdc pool (9/15) | `"398882345130"` | [064d1f5d…](https://stellar.expert/explorer/testnet/tx/064d1f5d0ad45e0aab33e8f4cba0e2068d9bf1aee5d01d32b78852e77413cecb) |
| 2026-12-24 12:46 | Trader swaps back (9/15) | `"399201375819"` | [64885d3c…](https://stellar.expert/explorer/testnet/tx/64885d3c48295640ae4875e7b7ee7806b27dd24616bc602d8b9d6f42c64f47da) |
| 2026-12-24 12:46 | Trader swaps 40000 TUSDC into the usdc pool (10/15) | `"398879838243"` | [92d4e448…](https://stellar.expert/explorer/testnet/tx/92d4e448733d1556237ce670c2c5a9ded648e074bd6d7942751f249dce05d6fa) |
| 2026-12-24 12:46 | Trader swaps back (10/15) | `"399201378694"` | [225eb411…](https://stellar.expert/explorer/testnet/tx/225eb41168b4c9fcaa503b1c9fd2aa263e87d5dd7a7b1269df80fa2ce35673c3) |
| 2026-12-24 12:46 | Trader swaps 40000 TUSDC into the usdc pool (11/15) | `"398877320976"` | [0d260ca8…](https://stellar.expert/explorer/testnet/tx/0d260ca8920d0d1553867ca808a6056be42862edbdd7a12148a2ec0590aeedd4) |
| 2026-12-24 12:46 | Trader swaps back (11/15) | `"399201381584"` | [b399c661…](https://stellar.expert/explorer/testnet/tx/b399c6613f1bc03d4867afd3237810a0cca76b59800a793010088001dd0854c6) |
| 2026-12-24 12:46 | Trader swaps 40000 TUSDC into the usdc pool (12/15) | `"398874793267"` | [f3ed91b5…](https://stellar.expert/explorer/testnet/tx/f3ed91b53f7c76c374c581928eeb8d7e2291adc3651ad60bf2ba3b1d016ca0ad) |
| 2026-12-24 12:47 | Trader swaps back (12/15) | `"399201384489"` | [dbca849c…](https://stellar.expert/explorer/testnet/tx/dbca849c0aba40672126e2b6acedeea87dc0ad99c9aa9139b7f9036cdecb87d6) |
| 2026-12-24 12:47 | Trader swaps 40000 TUSDC into the usdc pool (13/15) | `"398872255051"` | [e27916de…](https://stellar.expert/explorer/testnet/tx/e27916de588bbb33088d162ab825a6c5ddd9aea53af36a64eaf58b568cc18f33) |
| 2026-12-24 12:47 | Trader swaps back (13/15) | `"399201387406"` | [85f56871…](https://stellar.expert/explorer/testnet/tx/85f56871ac5eb43e947c2d01b1c96dc026cad22939aa7fb9be8f5877fe58656f) |
| 2026-12-24 12:47 | Trader swaps 40000 TUSDC into the usdc pool (14/15) | `"398869706264"` | [1aee821a…](https://stellar.expert/explorer/testnet/tx/1aee821a02bc7c83301f6cad4f4e048a2cab4ee64a6c60f67eede19452ce4ab6) |
| 2026-12-24 12:47 | Trader swaps back (14/15) | `"399201390337"` | [280fab34…](https://stellar.expert/explorer/testnet/tx/280fab3466fc4714de26ddf153de656a44cad0905d4dcd73f5c176864efa2584) |
| 2026-12-24 12:47 | Trader swaps 40000 TUSDC into the usdc pool (15/15) | `"398867146844"` | [316c5788…](https://stellar.expert/explorer/testnet/tx/316c57880eb9cdb61e2c6c6ca6c1dae5b2c645faa83698410b5eebb32421a820) |
| 2026-12-24 12:48 | Trader swaps back (15/15) | `"399201393282"` | [d39aac8f…](https://stellar.expert/explorer/testnet/tx/d39aac8f348ac511244dcac7c1c951f988b411bd8ede479385839952dca3985c) |
| 2026-12-24 12:48 | Trader swaps 8000 XLM into the xlm pool (1/6) | `"7713753347"` | [4cfc4350…](https://stellar.expert/explorer/testnet/tx/4cfc4350b9e3c437228cad4ed2f1729225d88358b647d35af18dbf69f45d276c) |
| 2026-12-24 12:48 | Trader swaps back (1/6) | `"79579412173"` | [f262c815…](https://stellar.expert/explorer/testnet/tx/f262c815862575e3dda34c9060375d5d0ffcc06c10a399f2ce4253afdf089798) |
| 2026-12-24 12:48 | Trader swaps 8000 XLM into the xlm pool (2/6) | `"7707101594"` | [67b18a2a…](https://stellar.expert/explorer/testnet/tx/67b18a2a3980261eb42678038d138e7b40e8ef079f50921546c0f954c9bba33a) |
| 2026-12-24 12:48 | Trader swaps back (2/6) | `"79579375965"` | [2f4e180c…](https://stellar.expert/explorer/testnet/tx/2f4e180c27e2d4453452b36b8ff60c8a83b248d8b163854c38060f4af3c8d9dc) |
| 2026-12-24 12:48 | Trader swaps 8000 XLM into the xlm pool (3/6) | `"7700459102"` | [0a9639b6…](https://stellar.expert/explorer/testnet/tx/0a9639b6bfe7114056a743733ce1792b06a2fe552eccff3950303f7c2711db29) |
| 2026-12-24 12:49 | Trader swaps back (3/6) | `"79579339785"` | [0c5345dd…](https://stellar.expert/explorer/testnet/tx/0c5345dd1ca42775c66e5ce42133e822935e55a1cc2c21e205d58a27459d1a18) |
| 2026-12-24 12:49 | Trader swaps 8000 XLM into the xlm pool (4/6) | `"7693825853"` | [6912966e…](https://stellar.expert/explorer/testnet/tx/6912966ea638ca14a7568c6de2ed33dd2d10086c55a99b4d293aff44f3c8191c) |
| 2026-12-24 12:49 | Trader swaps back (4/6) | `"79579303648"` | [462b8293…](https://stellar.expert/explorer/testnet/tx/462b8293a057c11b99551098cff47179979418c16331438a41a910378a9ca012) |
| 2026-12-24 12:49 | Trader swaps 8000 XLM into the xlm pool (5/6) | `"7687201830"` | [3c622f8a…](https://stellar.expert/explorer/testnet/tx/3c622f8a38c1c567f2b162e681a8c875ee5d4fc19d2983c8990613254e994329) |
| 2026-12-24 12:49 | Trader swaps back (5/6) | `"79579267544"` | [f323b970…](https://stellar.expert/explorer/testnet/tx/f323b970fb36af48215532998371bacf7d290006c0a2577e6540823538aa83c0) |
| 2026-12-24 12:49 | Trader swaps 8000 XLM into the xlm pool (6/6) | `"7680587016"` | [c45869d4…](https://stellar.expert/explorer/testnet/tx/c45869d4c4d421b8c7f975457c46c12fca4a588f28f1f12438f73798076d7a6c) |
| 2026-12-24 12:50 | Trader swaps back (6/6) | `"79579231476"` | [7ce8c41f…](https://stellar.expert/explorer/testnet/tx/7ce8c41fa1d17807186457a981541f4e3e43d61ac9fd6505631a1a9d19159a8a) |
| 2026-12-24 12:50 | Trader brings the xlm pool back to the feed price | `"3448824624"` | [d66228d3…](https://stellar.expert/explorer/testnet/tx/d66228d383f5fd2f68fdd0a653ec6a69a444fbcb3ce419b5554e41427aa9b98d) |
| 2026-12-24 12:50 | Books of the usdc strategy | `emissions=0 fees=442941727 idle=0 lp=79956084891 lp_value=80341666828 nav=80100641827 total_shares=80000000000000000` | read only |
| 2026-12-24 12:50 | Books of the xlm strategy | `emissions=0 fees=14779573 idle=46474 lp=1703054083 lp_value=9975187444 nav=9825606106 total_shares=10000000000000000` | read only |
| 2026-12-24 12:50 | **Fees are booked and split** | `-` |  |
| 2026-12-24 12:51 | Keeper harvests the usdc strategy | `null` | [75db4732…](https://stellar.expert/explorer/testnet/tx/75db4732cf5860ba138e047ff78b6227e799b2c0ee34ed20ce6a6a627808f63b) |
| 2026-12-24 12:51 | Keeper harvests the xlm strategy | `null` | [6cd30429…](https://stellar.expert/explorer/testnet/tx/6cd30429884642180d9bbfdb410c30b7573fee3b085bb095ffcfa0622a915945) |
| 2026-12-24 12:51 | Vault books the usdc strategy's gain or loss | `[{"gains_or_losses":"104062699","locked_fee":"0","prev_balance":"80104062699"}]` | [d67a4d86…](https://stellar.expert/explorer/testnet/tx/d67a4d86d3f2d2344913bcee3df92e8106b4ecaa681dc5f25ff60199946985a9) |
| 2026-12-24 12:51 | Vault manager locks the vault fee on the gain (usdc) | `[{"gains_or_losses":"0","locked_fee":"20812539","prev_balance":"80104062699"}]` | [7c8d8d90…](https://stellar.expert/explorer/testnet/tx/7c8d8d906d7a0d6c3f0b6a6e817a8a442e779315960a925f0c2f1756062c26b2) |
| 2026-12-24 12:51 | Fees distributed to the partner and the protocol (usdc) | `[["CDILICOGC4VMXADDCNQK2V2GAPAHLPULYVOOQ6KY36ZVJ5FDXNCLU3KW","20812539"]]` | [acefb6a0…](https://stellar.expert/explorer/testnet/tx/acefb6a01ef3ec3fa38296982fe9c5b986eb24b6ba94217c27aeaf017f44b7ef) |
| 2026-12-24 12:51 | Vault books the xlm strategy's gain or loss | `[{"gains_or_losses":"-170247382","locked_fee":"0","prev_balance":"9829752618"}]` | [0d568a50…](https://stellar.expert/explorer/testnet/tx/0d568a509c152e935301dcc77b39ed04737b8346bd7af1ed765e17dd67b2fdbd) |
| 2026-12-24 12:52 | Vault manager locks the vault fee on the gain (xlm) | `[{"gains_or_losses":"-170247382","locked_fee":"0","prev_balance":"9829752618"}]` | [25434661…](https://stellar.expert/explorer/testnet/tx/25434661da8eb59f1009872ef3552f0ac9318ea22ef34844ea2728b1b53e0bc9) |
| 2026-12-24 12:52 | Fees distributed to the partner and the protocol (xlm) | `[]` | [811958b2…](https://stellar.expert/explorer/testnet/tx/811958b2cab789d6e5499cc11c14bd27f1cd4f89db741af5b98c3cd7169b3c41) |
| 2026-12-24 12:52 | **ts-alice leaves both markets through the cooldown** | `-` |  |
| 2026-12-24 12:52 | ts-alice requests an exit of 4,999.9999000 shares from the usdc vault | `1798117039` | [45a4c8e0…](https://stellar.expert/explorer/testnet/tx/45a4c8e087c33007bcca15879ef47f0854ae1790f74077754965d05ee041bfc3) |
| 2026-12-24 12:52 | ts-alice requests an exit of 599.9999000 shares from the xlm vault | `1798117049` | [abfd9ec3…](https://stellar.expert/explorer/testnet/tx/abfd9ec31a6137c4354dc3d8442a74dbd50fe15599eebe889f52430c3f14acc3) |
| 2026-12-24 12:52 | REFUSED: ts-alice claims from the usdc market before the cooldown ends | `Error(Contract, #4)` | read only |
| 2026-12-24 12:52 | REFUSED: ts-alice claims from the xlm market before the cooldown ends | `Error(Contract, #4)` | read only |
| 2026-12-24 12:52 | **Period 2: more trading while ts-alice waits** | `-` |  |
| 2026-12-24 12:52 | Trader swaps 40000 TUSDC into the usdc pool (1/12) | `"398864608442"` | [df88aa5e…](https://stellar.expert/explorer/testnet/tx/df88aa5e55fe6c77158679364d19d897529d20e74dfa38501e548c37f767bae0) |
| 2026-12-24 12:52 | Trader swaps back (1/12) | `"399201396217"` | [61906995…](https://stellar.expert/explorer/testnet/tx/619069959ccd8f62d9a7959ab6207e2ea7f538c75776b919d8bee1577220f01f) |
| 2026-12-24 12:53 | Trader swaps 40000 TUSDC into the usdc pool (2/12) | `"398862027640"` | [7fb38c35…](https://stellar.expert/explorer/testnet/tx/7fb38c35977b67dee18a2e387febb60d9d13db2924797c65487f863b41a1822c) |
| 2026-12-24 12:53 | Trader swaps back (2/12) | `"399201399191"` | [1fda858f…](https://stellar.expert/explorer/testnet/tx/1fda858f6745db1e756edda78b71e204fbde76819e09e7052e9ac4ca80adfe1c) |
| 2026-12-24 12:53 | Trader swaps 40000 TUSDC into the usdc pool (3/12) | `"398859436009"` | [726654aa…](https://stellar.expert/explorer/testnet/tx/726654aa6524d0dd2025474097bdd6532b9d7ac5bcd856cb99a24147efa047c4) |
| 2026-12-24 12:53 | Trader swaps back (3/12) | `"399201402178"` | [ab036b6a…](https://stellar.expert/explorer/testnet/tx/ab036b6a94ad78b3212a8331fbf5691dd4d93c4eeba922832518b2ce1e28420f) |
| 2026-12-24 12:53 | Trader swaps 40000 TUSDC into the usdc pool (4/12) | `"398856833484"` | [655fb247…](https://stellar.expert/explorer/testnet/tx/655fb2475bbb3af90f06092338bdb2fd64491900ead0a2980be58f0612360d00) |
| 2026-12-24 12:53 | Trader swaps back (4/12) | `"399201405182"` | [584d1d21…](https://stellar.expert/explorer/testnet/tx/584d1d212cbe42e9dbddad94b3e5e9a178640f899a6b94deb3afc580222d33ce) |
| 2026-12-24 12:54 | Trader swaps 40000 TUSDC into the usdc pool (5/12) | `"398854219998"` | [df32b376…](https://stellar.expert/explorer/testnet/tx/df32b376c1f137dbb845dcb7c764f93da7f4e9be2f0fb47a02344fd7f9bdd0d5) |
| 2026-12-24 12:54 | Trader swaps back (5/12) | `"399201408200"` | [787535c6…](https://stellar.expert/explorer/testnet/tx/787535c660451146287c32a70c8f56044fe126c303de537ea88ea2d40fcdc9be) |
| 2026-12-24 12:54 | Trader swaps 40000 TUSDC into the usdc pool (6/12) | `"398851595485"` | [110669f6…](https://stellar.expert/explorer/testnet/tx/110669f648c997fbb178d66036a1e56796cbd4a2468dd685ca41d34df848362e) |
| 2026-12-24 12:54 | Trader swaps back (6/12) | `"399201411232"` | [6aefe532…](https://stellar.expert/explorer/testnet/tx/6aefe532c7aaa3add39ebd74e06233e19b7745d1001fa74a37caf6a17446b33a) |
| 2026-12-24 12:54 | Trader swaps 40000 TUSDC into the usdc pool (7/12) | `"398848959874"` | [c6cebb04…](https://stellar.expert/explorer/testnet/tx/c6cebb044fba408ce7db4db55f1df489c2135fb032330c06819bf368527ac17c) |
| 2026-12-24 12:54 | Trader swaps back (7/12) | `"399201414278"` | [8866e511…](https://stellar.expert/explorer/testnet/tx/8866e51199c8168c2d29d049dfa245f84b446a9e2d864cd0baac797d67b24ac5) |
| 2026-12-24 12:54 | Trader swaps 40000 TUSDC into the usdc pool (8/12) | `"398846313102"` | [cb2df66a…](https://stellar.expert/explorer/testnet/tx/cb2df66aecfe0e0b271df05faa4a5c7c771ad0ed9b1e5f248533b7b804c4319c) |
| 2026-12-24 12:55 | Trader swaps back (8/12) | `"399201417339"` | [37132b56…](https://stellar.expert/explorer/testnet/tx/37132b56a6e7658150d204e402c18eda1f96bee1aa5b78045c311f48a60ef2f1) |
| 2026-12-24 12:55 | Trader swaps 40000 TUSDC into the usdc pool (9/12) | `"398843655097"` | [39f96ed7…](https://stellar.expert/explorer/testnet/tx/39f96ed77bfec5eaf11468642bd68c7847cfa0feb2647aef962e2319550671ca) |
| 2026-12-24 12:55 | Trader swaps back (9/12) | `"399201420416"` | [064ff8ab…](https://stellar.expert/explorer/testnet/tx/064ff8abcb2a347596fc39eab43b16a291618e34cf909ecc9d14832f3ab50c98) |
| 2026-12-24 12:55 | Trader swaps 40000 TUSDC into the usdc pool (10/12) | `"398840985790"` | [fa5c976a…](https://stellar.expert/explorer/testnet/tx/fa5c976aa712232170d52030a9188b72854b2781aaf0c071dd1b126cf1328f3c) |
| 2026-12-24 12:55 | Trader swaps back (10/12) | `"399201423509"` | [74c53b9d…](https://stellar.expert/explorer/testnet/tx/74c53b9d8c2ee24e00f0b803e3465340ef283f1c98ef5aa2f3cdefb948a66e8c) |
| 2026-12-24 12:56 | Trader swaps 40000 TUSDC into the usdc pool (11/12) | `"398838305112"` | [ea12acfe…](https://stellar.expert/explorer/testnet/tx/ea12acfeb488f8ff4afd9f10f7863013a5e05f5fb99fc106e7c73627b7efa72a) |
| 2026-12-24 12:56 | Trader swaps back (11/12) | `"399201426614"` | [807666c7…](https://stellar.expert/explorer/testnet/tx/807666c7c9b9546b8e1099d8ded48968cb0f37e63a4d4eca92d21ffaa3c2699f) |
| 2026-12-24 12:56 | Trader swaps 40000 TUSDC into the usdc pool (12/12) | `"398835612994"` | [784f810c…](https://stellar.expert/explorer/testnet/tx/784f810cd28acbf6eb65f32b28afa3e508668f227d7b6e604364cc3ef207e4b5) |
| 2026-12-24 12:56 | Trader swaps back (12/12) | `"399201429737"` | [ad78aa4e…](https://stellar.expert/explorer/testnet/tx/ad78aa4e460e23c7833c45c96a74e7e411118c9143932a166e9fd335bdb32158) |
| 2026-12-24 12:56 | Trader swaps 8000 XLM into the xlm pool (1/4) | `"7794320889"` | [daa6b591…](https://stellar.expert/explorer/testnet/tx/daa6b5912fe33bd1b5a3d476ba087fe81799e9fa912eeb3e9aa2dd70b7fbf84d) |
| 2026-12-24 12:56 | Trader swaps back (1/4) | `"79579611172"` | [ac2d9b30…](https://stellar.expert/explorer/testnet/tx/ac2d9b30d943b568f26e57e50be92b78b59e7b16a5df6223c59891fc48f8d67b) |
| 2026-12-24 12:57 | Trader swaps 8000 XLM into the xlm pool (2/4) | `"7787580089"` | [fdf8e57e…](https://stellar.expert/explorer/testnet/tx/fdf8e57e5555899d1f34e7e15ba042ff9a28f6b8717ed2bbe2e7ad669bcd0cab) |
| 2026-12-24 12:57 | Trader swaps back (2/4) | `"79579574722"` | [20b107c2…](https://stellar.expert/explorer/testnet/tx/20b107c29a5aebcf79f28e530a4a276d79f47de9699de75b4f197654242157b7) |
| 2026-12-24 12:57 | Trader swaps 8000 XLM into the xlm pool (3/4) | `"7780848698"` | [1cc3a658…](https://stellar.expert/explorer/testnet/tx/1cc3a6584087799ab97df199522f098de6b272bdb97dde03fee4aa7dabf757bf) |
| 2026-12-24 12:57 | Trader swaps back (3/4) | `"79579538315"` | [a6a16f7c…](https://stellar.expert/explorer/testnet/tx/a6a16f7cd31c9d9259fe18a97060c711c23f857e7d5ec51f5612cf1586e9a350) |
| 2026-12-24 12:57 | Trader swaps 8000 XLM into the xlm pool (4/4) | `"7774126699"` | [1f63e686…](https://stellar.expert/explorer/testnet/tx/1f63e686cdd5ba366894db4739e061963a74db5eee0d84c5939aec384e969df1) |
| 2026-12-24 12:57 | Trader swaps back (4/4) | `"79579501954"` | [23ec339f…](https://stellar.expert/explorer/testnet/tx/23ec339f54407eba35d040ab2456845612bed4bc795e2c900bd1b7b3a4fa4e3d) |
| 2026-12-24 12:58 | Trader brings the xlm pool back to the feed price | `"409915780"` | [0c4ac947…](https://stellar.expert/explorer/testnet/tx/0c4ac947b76978df8e9058a741130f6bda76ac5961674933b26c89606e63c205) |
| 2026-12-24 12:58 | ts-alice claims the exit after the cooldown (usdc) | `"50231307223"` | [958b7ae8…](https://stellar.expert/explorer/testnet/tx/958b7ae87443a684437d06ed9d1a26af749dd5d29d05d6e27f4fc1e58b4ab793) |
| 2026-12-24 12:58 | ts-alice claims the exit after the cooldown (xlm) | `"5906970753"` | [216fc894…](https://stellar.expert/explorer/testnet/tx/216fc8941a6fa506aca75ecfad01fba9911f9aa6ea037d63537e45dffc8a0551) |
| 2026-12-24 12:58 | Books of the usdc strategy | `emissions=0 fees=797242732 idle=162337467 lp=30020294553 lp_value=30301716679 nav=30373148995 total_shares=30187058859564550` | read only |
| 2026-12-24 12:58 | Books of the xlm strategy | `emissions=0 fees=24649890 idle=58981144 lp=681225019 lp_value=3997973535 nav=3996985075 total_shares=4059933162531625` | read only |
| 2026-12-24 12:58 | Vault books the usdc strategy's gain or loss | `[{"gains_or_losses":"0","locked_fee":"71693571","prev_balance":"30373148994"}]` | [fdafcfc0…](https://stellar.expert/explorer/testnet/tx/fdafcfc0d40590382c03a4632979e39fa11e3eeb89302a35b985a8bcceac60a2) |
| 2026-12-24 12:58 | Vault manager locks the vault fee on the gain (usdc) | `[{"gains_or_losses":"0","locked_fee":"71693571","prev_balance":"30373148994"}]` | [f47d2a32…](https://stellar.expert/explorer/testnet/tx/f47d2a32bf92dc1b12ab4a99c305f4aede7a3344a8ce514b28fa60dbfe6c28fe) |
| 2026-12-24 12:58 | Fees distributed to the partner and the protocol (usdc) | `[["CDILICOGC4VMXADDCNQK2V2GAPAHLPULYVOOQ6KY36ZVJ5FDXNCLU3KW","71693571"]]` | [df30e7d6…](https://stellar.expert/explorer/testnet/tx/df30e7d65b5546e538833fde839b667d9e78ad525b54b22c46cf35cdb9b617dc) |
| 2026-12-24 12:58 | Vault books the xlm strategy's gain or loss | `[{"gains_or_losses":"-155047103","locked_fee":"0","prev_balance":"3996985075"}]` | [3aac22f5…](https://stellar.expert/explorer/testnet/tx/3aac22f5796f035323c05b89ba99611bb481ecde4cfc63406f58e6cb3d7448d7) |
| 2026-12-24 12:59 | Vault manager locks the vault fee on the gain (xlm) | `[{"gains_or_losses":"-155047103","locked_fee":"0","prev_balance":"3996985075"}]` | [34ca6005…](https://stellar.expert/explorer/testnet/tx/34ca6005c25bd14eef99ecb81d56cf1ce8ae4e52c4fccbb2749ef046a88448f8) |
| 2026-12-24 12:59 | Fees distributed to the partner and the protocol (xlm) | `[]` | [39a5b658…](https://stellar.expert/explorer/testnet/tx/39a5b658f53e560578751b3cc9f06bbaf833bca5cba9a40d6724fd32db6ff7dc) |
| 2026-12-24 12:59 | **ts-bob leaves half after the second period** | `-` |  |
| 2026-12-24 12:59 | ts-bob requests an exit of 1,500.0000000 shares from the usdc vault | `1798117464` | [8c06d218…](https://stellar.expert/explorer/testnet/tx/8c06d218ffe051999c89b2c1c1ca05a5d9005ed67140724ea02d96c316dfd3e5) |
| 2026-12-24 12:59 | ts-bob requests an exit of 200.0000000 shares from the xlm vault | `1798117474` | [5f05b255…](https://stellar.expert/explorer/testnet/tx/5f05b255b5cc6f8174c6d76b2ff15088a917993533964e026679f314b4ddad15) |
| 2026-12-24 12:59 | REFUSED: ts-bob claims from the usdc market before the cooldown ends | `Error(Contract, #4)` | read only |
| 2026-12-24 13:04 | Trader brings the xlm pool back to the feed price | `"303885875"` | [dd1bd369…](https://stellar.expert/explorer/testnet/tx/dd1bd3698f4a5846a16666b785c140d7a87e23634244f4737cef3ab3a24dced9) |
| 2026-12-24 13:05 | ts-bob claims the exit after the cooldown (usdc) | `"15150525974"` | [ee39fc96…](https://stellar.expert/explorer/testnet/tx/ee39fc96eba42e569fb8acfa83d0ccb6840464bdbab023f3633157c290e397a5) |
| 2026-12-24 13:05 | ts-bob claims the exit after the cooldown (xlm) | `"1996651855"` | [a68e13af…](https://stellar.expert/explorer/testnet/tx/a68e13afe5f0ba37c2483a563e2222240506716a99ab484d9f8da218277731bd) |
| 2026-12-24 13:05 | Books of the usdc strategy | `emissions=0 fees=797242732 idle=48256639 lp=15055184516 lp_value=15196167993 nav=15198836128 total_shares=15102941326410454` | read only |
| 2026-12-24 13:05 | Books of the xlm strategy | `emissions=0 fees=24669140 idle=24142477 lp=345718865 lp_value=2027062444 nav=2020798984 total_shares=2054516097767236` | read only |
| 2026-12-24 13:05 | **Stress market: deposits and first liquidity** | `-` |  |
| 2026-12-24 13:06 | Stress feed: TVOL at 100000000000000 (14 decimals), TUSDC at 1 | `` | [bfeddd6b…](https://stellar.expert/explorer/testnet/tx/bfeddd6be279a5120a5d1fb1923907da80a0dbc33ea1cb664719a5b7e62c1cfa) |
| 2026-12-24 13:06 | Mint 6000 TUSDC to ts-alice | `` | [cbeb2510…](https://stellar.expert/explorer/testnet/tx/cbeb2510ddb74fa3655b88d0f329a19a49be1e3bcc79d00e6eefd4f97ce8513d) |
| 2026-12-24 13:06 | Mint 5000 TUSDC to ts-bob | `` | [fc81b452…](https://stellar.expert/explorer/testnet/tx/fc81b4525a82cc7a36c161dce3802858ada7dd2c528e2c15edf4952ce001bb2d) |
| 2026-12-24 13:06 | ts-alice deposits 6000 TUSDC into the stress vault | `[["60000000000"],"60000000000",null]` | [a62ba6a6…](https://stellar.expert/explorer/testnet/tx/a62ba6a60b48b81521a783962fc38a5e01e5425b872309fc6f0df7914e672e77) |
| 2026-12-24 13:06 | ts-bob deposits 5000 TUSDC into the stress vault | `[["50000000000"],"50000000000",null]` | [dfa66b60…](https://stellar.expert/explorer/testnet/tx/dfa66b605845697a7d2c2823655bcbe421d3b691712924f850a4d983b30f3508) |
| 2026-12-24 13:06 | Vault manager moves 11000 TUSDC into the stress strategy | `null` | [086f81be…](https://stellar.expert/explorer/testnet/tx/086f81be5a37150618ed445a0f9aa92ba131280fc9820f837afae039f2ffe083) |
| 2026-12-24 14:06 | Stress feed: TVOL at 100000000000000 (14 decimals), TUSDC at 1 | `` | [7edfc1d8…](https://stellar.expert/explorer/testnet/tx/7edfc1d8f22b454b60f522c62fe8047ada19a9201a264efcc863829a0791bd35) |
| 2026-12-24 14:06 | REFUSED: Keeper invests 5,000 at once: too large for this pool | `Error(Contract, #454)` | read only |
| 2026-12-24 14:06 | Keeper swaps to the pool ratio and provides liquidity with 2500 TUSDC (stress) | `"12404174487"` | [4c6ba0c1…](https://stellar.expert/explorer/testnet/tx/4c6ba0c1a011ee86cf84e23c4af2c7eab3375936267a555d1848048e7471719b) |
| 2026-12-24 14:06 | Trader brings the stress pool back to the feed price | `"12530358803"` | [77865f7c…](https://stellar.expert/explorer/testnet/tx/77865f7c8a1dbd5b52b4134f3bf0557f1397ee8ecb5cc4a50e1ff1e8f9fccbd0) |
| 2026-12-24 14:06 | Keeper swaps to the pool ratio and provides liquidity with 2500 TUSDC (stress) | `"12404539863"` | [c9da0212…](https://stellar.expert/explorer/testnet/tx/c9da02128b92ae8f55984c73db823b8fccda679a70e2b3f22cc1ba159738480e) |
| 2026-12-24 14:07 | Trader brings the stress pool back to the feed price | `"12557611869"` | [356772d8…](https://stellar.expert/explorer/testnet/tx/356772d8ba865bdcb172d754343506a42692f7a351e056806498b799b15676fd) |
| 2026-12-24 14:07 | Keeper swaps to the pool ratio and provides liquidity with 2500 TUSDC (stress) | `"12405228848"` | [8f695730…](https://stellar.expert/explorer/testnet/tx/8f6957305e5e52091d2a101a1bd3d0490e08b88a5782b0e65cdabee1165b7a25) |
| 2026-12-24 14:07 | Trader brings the stress pool back to the feed price | `"12556758883"` | [bd53c230…](https://stellar.expert/explorer/testnet/tx/bd53c230b71fb6d6085ff5b4fd56aa8892ea217dfabba5d5ee7b68d83eef5fad) |
| 2026-12-24 14:07 | Keeper swaps to the pool ratio and provides liquidity with 2500 TUSDC (stress) | `"12405899638"` | [a38e9e73…](https://stellar.expert/explorer/testnet/tx/a38e9e73215f193c9ec03eba0a18034f6936172696d81430be1d1c6c527a2c69) |
| 2026-12-24 14:07 | Trader brings the stress pool back to the feed price | `"12555865002"` | [6419d474…](https://stellar.expert/explorer/testnet/tx/6419d474f397fc474832a0090c76e386a4a87084eead28191cf17302fa363f3c) |
| 2026-12-24 14:07 | Books of the stress strategy | `emissions=0 fees=2232077 idle=10000909381 lp=49619842836 lp_value=99246870967 nav=107759077283 total_shares=110000000000000000` | read only |
| 2026-12-24 14:07 | **Someone skews the pool by selling 30,000 TUSDC** | `-` |  |
| 2026-12-24 14:08 | Trader sells 30000 TUSDC and leaves the stress pool skewed | `"232762531234"` | [2e6b40eb…](https://stellar.expert/explorer/testnet/tx/2e6b40eb753f3c5d4dee3454d43433bb70d36d2949e2fd26ce3a2d19901966d9) |
| 2026-12-24 14:08 | Books of the stress strategy | `emissions=0 fees=18786265 idle=10000909381 lp=49619842836 lp_value=99263425155 nav=107775383158 total_shares=110000000000000000` | read only |
| 2026-12-24 14:08 | REFUSED: Keeper invests while the pool is away from the feed price | `Error(Contract, #422)` | read only |
| 2026-12-24 14:08 | Trader brings the stress pool back to the feed price | `"298703550153"` | [6c894d59…](https://stellar.expert/explorer/testnet/tx/6c894d5928fa25778acc4e9c191783a9897ab8201b5abbbb38834c80dae10303) |
| 2026-12-24 14:08 | **TVOL falls 10%: impermanent loss, not fees** | `-` |  |
| 2026-12-24 14:08 | Stress feed: TVOL at 90000000000000 (14 decimals), TUSDC at 1 | `` | [6efb022b…](https://stellar.expert/explorer/testnet/tx/6efb022be3c79bef930c149ec56ba5a2ca66b06bdadf17522f4bba36d56ca197) |
| 2026-12-24 14:08 | REFUSED: Keeper redeems before the pool has followed the feed | `Error(Contract, #422)` | read only |
| 2026-12-24 14:08 | Trader brings the stress pool back to the feed price | `"54254622605"` | [7b6e995c…](https://stellar.expert/explorer/testnet/tx/7b6e995c22ce385d43eb2716a38372a115a6f543cadd4b5b91fa659d02c48cc3) |
| 2026-12-24 14:08 | Books of the stress strategy | `emissions=0 fees=37231641 idle=10000909381 lp=49619842836 lp_value=94188893718 nav=102776969693 total_shares=110000000000000000` | read only |
| 2026-12-24 14:08 | **The provider removes 90% of the pool** | `-` |  |
| 2026-12-24 14:08 | Provider removes 90% of its liquidity from the stress pool | `["948994521046","854294157569"]` | [6396f499…](https://stellar.expert/explorer/testnet/tx/6396f499f13053f534525c4a7430f4ecab180188548b0b70440c832f779c951d) |
| 2026-12-24 14:08 | Books of the stress strategy | `emissions=0 fees=37231641 idle=10000909381 lp=49619842836 lp_value=94188893718 nav=102776969693 total_shares=110000000000000000` | read only |
| 2026-12-24 14:09 | Stress feed: TVOL at 90000000000000 (14 decimals), TUSDC at 1 | `` | [2d321d88…](https://stellar.expert/explorer/testnet/tx/2d321d886f9690c94ac50448d4b2ca365ce94884e3ef833c1db29c13119129e2) |
| 2026-12-24 14:09 | REFUSED: Keeper adds liquidity past the pool share cap | `Error(Contract, #411)` | read only |
| 2026-12-24 14:09 | REFUSED: Keeper redeems everything at once into the thin pool | `Error(Contract, #454)` | read only |
| 2026-12-24 14:09 | Provider adds 100000 TUSDC and the matching TVOL to the stress pool | `[["1110852172685","1000000000000"],"1053501293464"]` | [58623800…](https://stellar.expert/explorer/testnet/tx/586238004cee541b1b7dcfbde885cce193a34411a94fe84488eaca0401be3bbe) |
| 2026-12-24 14:09 | Keeper redeems 12404960709 LP shares to idle (stress) | `"23393958618"` | [7d68fcec…](https://stellar.expert/explorer/testnet/tx/7d68fcec44799927e21c16f7fa5b2fcd3ed2bec8cfe0c5af77671cce70f529aa) |
| 2026-12-24 14:09 | Books of the stress strategy | `emissions=0 fees=37231641 idle=33394867999 lp=37214882127 lp_value=70642216574 nav=102977451324 total_shares=110000000000000000` | read only |
| 2026-12-24 14:09 | **The feed dies: nothing is priced until the admin unwinds** | `-` |  |
| 2026-12-24 14:09 | ts-alice requests an exit of 5,999.9999000 shares from the stress vault | `1798121674` | [e0493a3e…](https://stellar.expert/explorer/testnet/tx/e0493a3e00d9d88909390d683781f62dc4360cef88a41d20264458be2a77053e) |
| 2026-12-24 14:09 | ts-bob requests an exit of 5,000.0000000 shares from the stress vault | `1798121684` | [79e56148…](https://stellar.expert/explorer/testnet/tx/79e561488f8372668939730b3d22f2d8fa1e0cc8c31b776d8cd22ac04cbd093f) |
| 2026-12-24 14:20 | REFUSED: Balance with a dead feed | `Error(Contract, #422)` | read only |
| 2026-12-24 14:20 | REFUSED: ts-alice claims with a dead feed | `Error(Contract, #422)` | read only |
| 2026-12-24 14:20 | Admin unwinds the stress position while the feed is dead | `"68732475214"` | [0733d433…](https://stellar.expert/explorer/testnet/tx/0733d43363d05bce84981a6ab8bb12ef2cb4f7e3f44a26de9b4d861d887e2d09) |
| 2026-12-24 14:21 | ts-alice claims the exit after the cooldown (stress) | `"55705822642"` | [8713208a…](https://stellar.expert/explorer/testnet/tx/8713208adf9ccef32e91b25c126228004eb620109cdf2ed0c54794aaaaaa069e) |
| 2026-12-24 14:21 | ts-bob claims the exit after the cooldown (stress) | `"46421519642"` | [0b3a7a7b…](https://stellar.expert/explorer/testnet/tx/0b3a7a7be98b458b334a227b1b6b2eea9faf7b20fafa369856571dfea192049c) |
| 2026-12-24 14:21 | Books of the stress strategy | `emissions=0 fees=37231641 idle=929 lp=0 lp_value=0 nav=929 total_shares=1000690602` | read only |
