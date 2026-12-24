# Aquarius liquidity: testnet demo

The strategy runs behind DeFindex vaults on Stellar testnet, on pools created through **Aquarius's own
testnet router**, with **Reflector's live testnet feed** for prices. Two users deposit XLM and TUSDC,
the keeper swaps and provides liquidity, others trade in the pools, the fees are split, and the users
leave through the cooldown. A third market, with a price feed we control, shows what happens when
things go wrong. Every scenario transaction is in [`run-log.md`](run-log.md) with a stellar.expert link. The
figures below are from that run; the live numbers keep moving.

dApp: https://the-strategists-demo.vercel.app/#aquarius

## Deployment (testnet)

| | XLM market | TUSDC market | Stress market |
|---|---|---|---|
| Deposits | XLM | TUSDC | TUSDC |
| Pool | XLM/TUSDC, constant product, 0.3% | TUSDC/TUSDT, stable, 0.1% | TUSDC/TVOL, constant product, 0.3% |
| Prices | Reflector, live | Reflector, live | our own Reflector contract |
| Vault | [`CBKGH…SU6SR`](https://stellar.expert/explorer/testnet/contract/CBKGHWOGCDPX2MDP36DYTMIBVFBE6463V3EAJWUZ2WBANIB6GW7SU6SR) | [`CBA3E…XFQIA`](https://stellar.expert/explorer/testnet/contract/CBA3E7XHOREW7UXWQ7FHEHBJLOCYWHM7XNNJ67ELUOYNRROUF4ZXFQIA) | [`CAJJP…6VP5G`](https://stellar.expert/explorer/testnet/contract/CAJJPXQ3R4R2U63D6EO4S27KGLVCZNVEKEEFOR4R4PA2D46QQWQ6VP5G) |
| Strategy | [`CDJ4Y…UUQXD`](https://stellar.expert/explorer/testnet/contract/CDJ4YGKAP43VOUVD4JTKVYNO3CZHPA6BOU5O4D7ZOUHORSM2ORFUUQXD) | [`CBCWM…5Z3KV`](https://stellar.expert/explorer/testnet/contract/CBCWMGQOUTN3TXCWKFYQNYRGYMHSMNBOGCUYPW7I6TU2C3MWA2X5Z3KV) | [`CCCJX…2WIBY`](https://stellar.expert/explorer/testnet/contract/CCCJXUX6MLP63DKWA7DG34U4DITHFLDAQPTPHMLQQ4I6B3U2NSO2WIBY) |
| Exit cooldown, 5 minutes | [`CD3FB…VLJCF`](https://stellar.expert/explorer/testnet/contract/CD3FBLSFVACLSNHRQUXHGIIIKL36W7J6CYA7WMDOSMA2VTIJ3GIVLJCF) | [`CCURP…RJYVB`](https://stellar.expert/explorer/testnet/contract/CCURPVJXG27TF5CR2NZW2EHXN2PWDFCHMMS2CEE5KYNUKHK3VILRJYVB) | [`CB4AU…ASAW6`](https://stellar.expert/explorer/testnet/contract/CB4AU7FGJFTEKTHXFKLGHEOLHBDXDFQDAPEAVN3VF52VSKPUVH2ASAW6) |
| Pool contract | [`CBJ23…QS7VJ`](https://stellar.expert/explorer/testnet/contract/CBJ23WPABSMXI2NK23CF732TL5R4WY4BRHI2ZT5XI3JJIUU4VDPQS7VJ) | [`CBFRJ…UBKKP`](https://stellar.expert/explorer/testnet/contract/CBFRJUVSIH6BMCF5PVJFHGPQXJPWTLVQCNBHKG3UAY5IOTMUZ5PUBKKP) | [`CD5IW…LSTL3`](https://stellar.expert/explorer/testnet/contract/CD5IWTPBNPCY7EZHF7JOE2CCZ66HH6IFRX2KSUSUQFO6WLBRFSDLSTL3) |

| Shared | Address |
|---|---|
| Aquarius router | [`CBCFTQSPDBAIZ6R6PJQKSQWKNKWH2QIV3I4J72SHWBIK3ADRRAM5A6GD`](https://stellar.expert/explorer/testnet/contract/CBCFTQSPDBAIZ6R6PJQKSQWKNKWH2QIV3I4J72SHWBIK3ADRRAM5A6GD) |
| Reflector testnet feed (exchange prices, USD) | [`CCYOZJCOPG34LLQQ7N24YXBM7LL62R7ONMZ3G6WZAAYPB5OYKOMJRN63`](https://stellar.expert/explorer/testnet/contract/CCYOZJCOPG34LLQQ7N24YXBM7LL62R7ONMZ3G6WZAAYPB5OYKOMJRN63) |
| Feed for the stress market | [`CAMD54TEMOB5SUH2F7SKXSESF66WVRSNZUL2PQUUHUITRJK3SDYAXKYF`](https://stellar.expert/explorer/testnet/contract/CAMD54TEMOB5SUH2F7SKXSESF66WVRSNZUL2PQUUHUITRJK3SDYAXKYF) |
| TUSDC | [`CDILICOGC4VMXADDCNQK2V2GAPAHLPULYVOOQ6KY36ZVJ5FDXNCLU3KW`](https://stellar.expert/explorer/testnet/contract/CDILICOGC4VMXADDCNQK2V2GAPAHLPULYVOOQ6KY36ZVJ5FDXNCLU3KW) |
| TUSDT | [`CDKDUP4XPUAEUSXYFQH6ODOP3GT5TOQBJ64RPDAKW23WZSUUB3AWL4LX`](https://stellar.expert/explorer/testnet/contract/CDKDUP4XPUAEUSXYFQH6ODOP3GT5TOQBJ64RPDAKW23WZSUUB3AWL4LX) |
| TVOL | [`CCCC3QZ3HFGQT35LW5LOAORLO2LRCWF2GZT36AQ7IBHMJFIOBOEBOMHR`](https://stellar.expert/explorer/testnet/contract/CCCC3QZ3HFGQT35LW5LOAORLO2LRCWF2GZT36AQ7IBHMJFIOBOEBOMHR) |

Full addresses: [`testnet.aquarius-lp.json`](../../testnet.aquarius-lp.json).
Wasm sha256, built with `stellar contract build`: strategy `7dff5d2b62a013c3c2474fc8388dcf99ad7941e6bd1541ae6fb6929ffdfcecdb`,
exit cooldown `254f68d2c2b9a79fb71a8b45de3e6dd4d2d6e211b1991dea2c9849ca082ce6a5`.

The vaults charge 20% of gains: 80% of that goes to the partner and 20% to the infrastructure
provider. XLM is testnet's native asset. TUSDC and TUSDT are test tokens, priced with Reflector's USDC
and USDT.

## Two users, two periods

| Step | TUSDC market | XLM market |
|---|---|---|
| Deposits | Alice 5,000, Bob 3,000 ([21ee84df…](https://stellar.expert/explorer/testnet/tx/21ee84dff36509262fa1793cee9557cd02331267d68cd37158ce7e57be0d01d8), [2cb1116f…](https://stellar.expert/explorer/testnet/tx/2cb1116f76577e7e1b7425f2c4f9842f8be930f4c63d48001cb26a6a56ef5682)) | Alice 600, Bob 400 ([218b446c…](https://stellar.expert/explorer/testnet/tx/218b446c6ee7d6f55473744871aa036587c694034d7a0905d13c143cc6cff2f5), [a8b528f1…](https://stellar.expert/explorer/testnet/tx/a8b528f15235ea97842d516f1e1d35e6e7a58cda172ca347047f5f3dc793c58d)) |
| Swap and liquidity | two steps of 4,000 ([039135ac…](https://stellar.expert/explorer/testnet/tx/039135ac3c55f7e172be4f136b3e419bb376445b25c7d0d67dc97f4816d3171a), [71df41e6…](https://stellar.expert/explorer/testnet/tx/71df41e61b5a827002d4cecab3588cfbbae630efd3e595b5dec281fb64f24952)) | two steps of 500 ([b9185d73…](https://stellar.expert/explorer/testnet/tx/b9185d73321b2759938fa28312edf895a5d4cb949f8aea6fb23c11420b294db3), [4b7d368f…](https://stellar.expert/explorer/testnet/tx/4b7d368f2b72ead180ff53fa16cfd503aff827fd0b282b7cc34404219b6434c6)) |
| Value after entering | 7,965.85 | 980.48 |
| Trading fees, period 1 | 44.29 | 1.48 |
| Vault result, period 1 | gain 10.41, fee 2.08 ([acefb6a0…](https://stellar.expert/explorer/testnet/tx/acefb6a01ef3ec3fa38296982fe9c5b986eb24b6ba94217c27aeaf017f44b7ef)) | loss 17.02, no fee charged |
| Alice tries to leave at once | refused | refused |
| Alice leaves after 5 minutes | **5,023.13** ([958b7ae8…](https://stellar.expert/explorer/testnet/tx/958b7ae87443a684437d06ed9d1a26af749dd5d29d05d6e27f4fc1e58b4ab793)) | **590.70** ([216fc894…](https://stellar.expert/explorer/testnet/tx/216fc8941a6fa506aca75ecfad01fba9911f9aa6ea037d63537e45dffc8a0551)) |
| Vault fee, period 2 | 7.17 ([df30e7d6…](https://stellar.expert/explorer/testnet/tx/df30e7d65b5546e538833fde839b667d9e78ad525b54b22c46cf35cdb9b617dc)) | none, the earlier loss is not recovered |
| Bob leaves with half his shares | **1,515.05** ([ee39fc96…](https://stellar.expert/explorer/testnet/tx/ee39fc96eba42e569fb8acfa83d0ccb6840464bdbab023f3633157c290e397a5)) | **199.67** ([a68e13af…](https://stellar.expert/explorer/testnet/tx/a68e13afe5f0ba37c2483a563e2222240506716a99ab484d9f8da218277731bd)) |

Early exits fail in both places: in the vault with error 142 (the strategy refused the recipient) and
in the exit contract with error 4 (cooldown active). Refusals here and below were simulated against the live
contracts, so they appear in the log without a transaction.

Bob did better than Alice partly because she left first. The strategy holds back a fixed exit cost from whoever
leaves (1.5% in the XLM market, 0.3% in the TUSDC one), and what the exit did not use, 5.90 XLM and 16.23 TUSDC,
stayed with Bob. That is most of Alice's XLM loss.

**Where the money is** at the end of the scenario, with liquidity at the feed price:

| | TUSDC market | XLM market |
|---|---|---|
| Deposited | 8,000.0000000 | 1,000.0000000 |
| Paid to Alice and Bob | 6,538.1833197 | 790.3622608 |
| Vault fee, partner | 7.4004889 | 0 |
| Vault fee, infrastructure | 1.8501221 | 0 |
| Still in the strategy | 1,524.4424632 | 205.1204921 |
| **Total** | **8,071.8763939** | **995.4827529** |
| Trading fees counted by the strategy | 79.7242732 | 2.4669140 |
| Entry and exit costs, and price moves (the remainder) | -7.8478793 | -6.9841611 |

Reading it: we traded the TUSDC pool hard ourselves, 27 round trips of 40,000, far more than a real pool of
that size sees, so that fees would show within minutes. The XLM market shows the other side: a few
minutes of fees do not pay the cost of getting in and out, and XLM's price moved meanwhile. Expected
returns on real volumes are in the [economic design](../../docs/strategies/aquarius-lp/economic-design.md).

## When things go wrong (stress market)

Alice deposits 6,000 TUSDC and Bob 5,000; 10,000 goes into the pool.

| Event | What happened |
|---|---|
| The keeper invests 5,000 at once | Refused: the swap would pay more than 2% under the feed price (error 454). Four steps of 2,500 pass. |
| Someone sells 30,000 TUSDC into the pool ([2e6b40eb…](https://stellar.expert/explorer/testnet/tx/2e6b40eb753f3c5d4dee3454d43433bb70d36d2949e2fd26ce3a2d19901966d9)) | The reported value goes from 10,775.91 to 10,777.54: only the fee that swap paid. The keeper cannot trade until the price is back (error 422). |
| TVOL falls 10% ([6efb022b…](https://stellar.expert/explorer/testnet/tx/6efb022be3c79bef930c149ec56ba5a2ca66b06bdadf17522f4bba36d56ca197)) | The liquidity goes from 9,926.34 to 9,418.89, down 5.1%, as the formula predicts. The fee counter ignores the fall: it rises 1.84, from the trades that brought the pool back. |
| The provider removes 90% of its liquidity ([6396f499…](https://stellar.expert/explorer/testnet/tx/6396f499f13053f534525c4a7430f4ecab180188548b0b70440c832f779c951d)) | The reported value does not change. Adding liquidity is refused (pool share cap, error 411), and so is leaving all at once at a bad price (error 454). Once liquidity returns, the keeper takes out a quarter ([7d68fcec…](https://stellar.expert/explorer/testnet/tx/7d68fcec44799927e21c16f7fa5b2fcd3ed2bec8cfe0c5af77671cce70f529aa)). |
| The feed stops | No balance and no exits (error 422): nothing is paid at a guessed price. The admin unwinds ([0733d433…](https://stellar.expert/explorer/testnet/tx/0733d43363d05bce84981a6ab8bb12ef2cb4f7e3f44a26de9b4d861d887e2d09)) and both users claim: Alice 5,570.58 ([8713208a…](https://stellar.expert/explorer/testnet/tx/8713208adf9ccef32e91b25c126228004eb620109cdf2ed0c54794aaaaaa069e)), Bob 4,642.15 ([0b3a7a7b…](https://stellar.expert/explorer/testnet/tx/0b3a7a7be98b458b334a227b1b6b2eea9faf7b20fafa369856571dfea192049c)). |

In all, 11,000 TUSDC went in and 10,212.73 came out. The loss is the price fall and the cost of six
trades.

Not shown here: selling AQUA rewards. Aquarius decides which pools get them and these test pools get
none, so `harvest` runs with nothing to claim. The sale is covered by the test
`rewards_are_claimed_sold_and_reported_apart_from_fees`.

## Try it yourself

1. Get testnet XLM from [Friendbot](https://friendbot.stellar.org), and TUSDC from the faucet in the
   dApp's RWA view.
2. Open the Aquarius view, choose the asset, deposit.
3. Request an exit, wait 5 minutes, claim within a day.

## Reproduce

```bash
cd testnet/aquarius-lp                    # keys: see demo/rwa-yield-sharing/README.md
./setup.sh pools && ./setup.sh contracts  # addresses go to ../../testnet.aquarius-lp.json
./scenario.sh period1 && ./scenario.sh period2
./scenario.sh stress1 && ./scenario.sh stress2
./keeper.sh loop                          # optional: keeps both live markets invested and traded
```

The provider account needs about 60,000 testnet XLM for the XLM pool. To deploy again from zero, move
`testnet.aquarius-lp.json` away first.

## Error codes in the log

| Code | From | Meaning |
|---|---|---|
| 4 | exit cooldown | the wait is not over |
| 142 | vault | the strategy refused the withdrawal |
| 411 | strategy | over a cap |
| 422 | strategy | no live price, or pool and feed disagree |
| 454 | strategy | the trade would lose more than allowed |
