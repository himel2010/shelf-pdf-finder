//! Output-stability lock (golden hashes). Every engine is rendered at FIVE
//! fixed seeds and its raw pixel bytes hashed; two full covers and one
//! alternate take lock the whole pipeline (selection + palette + chrome + grain).
//! Expected values were captured from the approved v3 output and hold for
//! both debug and release profiles.
//!
//! WHY: "same text in, same pixels out, forever" is the product promise. If
//! this test fails, a change altered cover output for books that already
//! have covers on users' disks. That must never happen silently — either
//! revert the change, or bump the hashes deliberately in one reviewable
//! commit and say why. Eight seeds per engine mean an edit to any branch a
//! seed exercises (mode choices, parameter draws) is caught.

use sha2::{Digest, Sha256};
use shelf_core::cover::{make_cover, CoverJob};
use shelf_core::corpus::{book_text, BOOKS};
use shelf_core::{canvas, engines, palette, pcg::Pcg64};

fn hex(data: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(data);
    format!("{:x}", h.finalize())
}

/// seeds per engine — see the test for the exact seed formula
const SEEDS: usize = 8;

/// (engine name, [sha256 of raw RGBA bytes per seed])
const ENGINE_HASHES: &[(&str, [&str; SEEDS])] = &[
    ("reaction_diffusion", [
        "a811d9eb17c60c56f23843a3d224cb37a7566fa2018af4e081579bcb50537762",
        "4f8ed6ccc2ca0bb76ac6760d5b6c3fe4315398ee88bd64661ee57f2b67b552ed",
        "a4c70a13a44d527dccdddbf289853aed6d411e59694750acb10417512b1ff18c",
        "7a9154fdefbd563c8a4ff17ce7e152f7ddf0b7d18e94438d30203f4b3697d34c",
        "95eed1a6ca96b9347a80d5deb60b5782360f5db6feac40d5c8c2f8d27ad559d0",
        "2d3ad3a1d9f8710031078600aa0ef2477f6ea98bbdaf8a3640a30913722d0c2f",
        "5deca1a146e7f54935d6970d2a52a5868eda2c2dd5a8df133cf786b9b56d5044",
        "0fefb523f59cd4cb93368d67b601722e886a3ceb274bf26307c45d83d7b4a8cb",
    ]),
    ("strange_attractor", [
        "d95727d3bc2217a4547fd9da0ea22b24d1b62e984e153c799b37270a7870c6f8",
        "d8cc81d84780dba81ce7855c244ab8af98be372601abc4b9fd5b95b2572fe5e1",
        "ecddce81f1fbc4b94c42dad854b50f75addf6de99adb0c7d8c118e97130d4442",
        "b6624475d4b3144227a9f5b173a4629d613b84cc8c7e4cafad2553ab713769d1",
        "08547638bf159fffb3396371221431ea7158d636f3814b040080c4d109e3194f",
        "08378597231eeb2eec159f3063ee3fa0ee3ac93e6a00bc204ce0bfc57400c958",
        "1b1e23bf715b176586b72d5b5c1b03276da32c24263410e7909ac79cb1883ce3",
        "2d69bd0fb85f8f9a8605b187b1aa7ab907a288af0164e0fafb0d868990e6d3ff",
    ]),
    ("dag_network", [
        "fc9dee4fe5295de54288eb86be8730b6d1f7e95141033b5b28bf9b2ab1a7d09c",
        "9e829ea58acc4c17ec510a2698ab6e517537f9df2f09271fd7c6b55dbc2e8285",
        "44b330a3f74bf6e9845df2e25db597ec0febd082c476d42dc06f9c1d817533e3",
        "171b525741be3999ea91144ce3ac8d7463b607459837cc21788f24fbee9f5c35",
        "1b457d59bcb29eba5dae8e40c804ee78ec6993165d6de880acd74c0c5a8c9e88",
        "b86a229fa61711ec9cd633ea0d986dde459b2aa14189b1b07e736dbc1e82f8b2",
        "c60f6ea31bd51b38a298941ca728438b0c86a4b6390cb2480bd74e98d42262f0",
        "580a73d22a6ceb1683c868a1681412414e1c559f643282460898600f890fe199",
    ]),
    ("fbm_contour", [
        "f695d840d1a28a8a4fb4851d891e248cb38962d9755fe4a7aab4f08cda454ba0",
        "880d73fd4af0062dc0d9b6640d281a6c48515c0cc35afbd997fab4041babdd5c",
        "59903904edb19a7287164977de7e37203805ff3c4e8d6f90b0377f3859243467",
        "d0d654177ab692dae75c36567c40f96949a6c80e8791081fe97c50f607d340d3",
        "320aba8f16675f1d98ba5ba5b37ec5d15975898d91108802477cdc01a0f6f267",
        "48cbfc1a19ab254edad58f6fd444f691805a4af50045def314232cde50792e36",
        "fd91eccf109f5d06677d89cdb667041e09218f1387b61f137a643df6564e346c",
        "6271135f5d643446ca87d4f46fc5fcea0a572f2ac8c928d817634a73b38d853b",
    ]),
    ("flow_field", [
        "5ef131665baf6be1e00a0c26fc29086dde335d4fbe54a52f390ea9261fb8a68d",
        "ac1b9a0b4d9bc781b95e1e4dd3cac9c6741abd318e7a219a5b58f72b050a4d20",
        "9962a35f73228c618712d06727d128bd06efd9564ddf87beca88ff9f5aa1107a",
        "0e6a6cdd8b7edcaba969d1d72e213f67f322c0cd1282d05b4bf7c4ee87eaec4d",
        "6bf9be40234fbb4c0fc203dec19ba24c3c425cedb2e692b93d05b405ab98fd21",
        "d83dd9e649315b5388e1769578952ccf8b97afdbcc5ec46224dfd41e3f2e9fcf",
        "050daedd776452bc5139a14d4e249ca4b4287171cc423a4aca86ad98c0582fa7",
        "5cdaaaaaa142f65fa004a6ec95eb4766b58bebb2b4dec87c4d77fb230d372232",
    ]),
    ("hilbert", [
        "b7c1a7b1fe79969595555b96db6173a5378e6d4830a3f59cce522f25294c9872",
        "68dcbeb7c37b83bd6b32a3da519752c5c0bd47a3acd5eab0dad6c21587c04d37",
        "8e1dcef07986da626514820101a83d187cb833173476edca5f1a70ee4ab09e95",
        "0ad7ee9a82d4699be269d287012810fc60116f0233eeb96ce99925427f0f04a5",
        "cab7ba7844b1375bd88588328f492b631c35732fec10d582cc7824d2ed23cce0",
        "5c428c14c04fa092fbb871a392a84646bee92835cfaaadec0f3d74da6ffa68e3",
        "aa7f94e444e0e9253bbbccf1ce9a207843921c13fd4ef1726f7e764396bad26e",
        "ec04a38a21fbaa28c7699d00fda735569e7b751a95e6d3753bc98e265aae9b26",
    ]),
    ("dla", [
        "85310e02eda5ec5312fec99a14eff62077703e26de61152cd523b4d8e86b4036",
        "d714c5777d3e01ee7b1f8830d344771e99d62fa938f8d0d7382e63dcfb88a9f5",
        "ab5c291ad28dfc72f717814cc4b991c24f12fdda25847652277828d4d09b461b",
        "e97b0975841db4c14c529c5a1f3e7495c26370b32c9664a5f7dffc6116218c8e",
        "69feda6fcec89b0304f154b7056e9b744403504303f5fadb99ba5935850d8b20",
        "0d626e34b13b600a6d443d4c89b9f190928633fe0ca97222c63296f630e235f6",
        "268399cc854e17669cfda81c8996c8497682fd276c8c643d9e8bcc0b21ed25eb",
        "2e3c6788a68ed75d0486e1c5365f0d52bbce50ffa6090c0d5e48e4af1db15e38",
    ]),
    ("physarum", [
        "6d46985f237fa20bbcbbf843b27bde63a73bb927463096da9121712db11d0df5",
        "5731f01cd6788baa3fd182d739a5e4362a29d829bcad661af213be44c4235ad7",
        "2201886d77e82d16f252db7ff456c285819a4e20a7ba2bf6b5aa6f62c576df9a",
        "d2749d675f759f081778549e6ecef191a520791e112be08d7a7a8fc4d1018a7a",
        "b3528bc0a7f45dc854b10c25c8cde922706a2c6e0f571f1f43bc0befeeba8c61",
        "8271ee1f6b76fd32d93fb5c603b0dba5fc1baaaf5a7c7b737355d6ef246f71ff",
        "01d917f69870325bcf23034cfce649366c18a83171f57e39c99cae29359d2c08",
        "6f28b3ec1f6c76e1da633d39b7dee7aa7562ced4f084888895273b8ac5d634b7",
    ]),
    ("harmonograph", [
        "7f05fa902baa2d798a2c827342d1d7252cd6dc9ddefde5f29449bb935f2437c9",
        "5ad89193e10a8a9e0f65164b47f793bf82cdb113f7b611828207c39ebe1a3dac",
        "f39d897305c296e19a276536a27281fafc5048f871c2bf8466da7737f13b298b",
        "f5259c56f5d66f8658cdfe0c9e5e10dd6ee997111cf20843afba1db313c97164",
        "818677f2e9c3db7f4fc99f69e090adefb81e8fbd5360be1e56ccaabccb280ae4",
        "e6e46cf3892c5978f4d8574a988922031928cb44a79e8b8b5630a156311465e9",
        "365830f3fcbea49a1df39dc612f5c27b7e3033a76493ea19a091eee0735c6bf7",
        "d307ce3ce0b4c50f9df27397cd9776fbf28171d4658d11b58d2314cd86f9999f",
    ]),
    ("circle_packing", [
        "28bf0dcce6cd9cfb53b6577771b92b75f53b5f379d27487ac324ce26c976ee5b",
        "e7eb3e1f5dfa3dc45fa008e166a9ffc00c1e1c7992ede1e376c949325f82e679",
        "3589d99226fcbe2258e046f58af085a87fd00a91434680cfe74c969774699299",
        "50a73aedc9512ca8c60fe9665eee7e49d4f5ad45131b2fbf7b4af3f6435da7de",
        "0b156c19259df1c25158a23c863cbc2beead44ac6f5039445fbe7fc8c4340e2b",
        "8510470127010c750808d4e9072a445c5257170b2dc33244633a0bcc530ef2b0",
        "e2d9ceff31d880a7f4f1609601da479a577b097c4a1434ecb0fac50cfa6bf092",
        "8881859be90915c82e3eeb727593785837d9bbeaa2472b2f30b503119ed1de3f",
    ]),
    ("type_river", [
        "963cb513835fbf7240f070777e2bbe04666224a174ca9bdd8e8e6c3171540f92",
        "80f604a608fdaefcb485e51f8abcd9e678e5d58b11f74b9b4c5cfe5c2a2e2f94",
        "b6519bb4426ec04cf743575fe62cf1b95e39a7d4d96d864b064de892fbfb1e7b",
        "41f91946aeb41f5dba953b86a045cedbcb285146da44123d363bedb8c2424ae6",
        "0f262763b84ba0dbadee52f9f8d7459c0e5a297dad3296279b38e28d6bef0b43",
        "b8250eb61ed51ae0edcf5d80917337ea956ad8cb7b67989530aa49e6671e4706",
        "324b455842d7fd30b4af9f176d696cf05fc5d957cc7024c3452a463db125b691",
        "2f38e0b3f725b0ac58da48e28e39ab2d9fc152cd708e9c9188a2464e13eec070",
    ]),
    ("recursive_subdivision", [
        "b5639b300acdedd59292650e305bab461488cdd94febb42b4addc14dc6d375b5",
        "2120b238fc97db9c1c11cafe048b6810fa3aaa54b95ef4f8ae2f9f7d2d74173a",
        "8fbd611683b1f0b63c2b9df9d091e0ce6f63f7e5f7a9e4dd8aabc0c192e336ee",
        "abc46059dc6b5f5c6077064795b65a611cb84f58e8ecb979d9a311b298ade5ef",
        "03f71bfa4ea8f137937bdda0759eb1b4e67bdbb8b460e871a7df01738788aa35",
        "0c572209d39650bbf42acac5e3560c1e69fccb1b4917b37e07b39d7bf9418046",
        "abb69d5c47c091c87e8d07cfb23f78b194a8e4d639a3c5daa5ea8bba76d60213",
        "4df2dac297c3b7846eef3d09c6f94c34a0c23e8950ebe249bc7287ccff6c8f36",
    ]),
    ("lattice", [
        "2d68e13380bad0a929b503093bbce220e6b6896bb45e7b24a0415acb9a33b07d",
        "85e3066f87b194d4d6caa2e4b046200cc5c682c9e302a8843687c0b957e359dd",
        "aa1a80bb22e220e8d3b8410c40481d08e55db8e8637855d4fcd5d847f3a39ae5",
        "653e3632b69b5466d5f9687d467b58e957ed0f954b1f7c39c6b406ef7be42a78",
        "6fb44dc2e042d2944b5c9cfcdb55c209d6b951824010f397e2592a4a31093595",
        "a26c52e9f074cfe88f876bade29efb0d812a43d94ba67881bd2abfc96d2f4304",
        "d356fe21986e59e2dfc2b0d4b372dbf1e77c7e04751f6f095f1468253f7a1b43",
        "feb08a50caeaeaf0ce3475133181ef445ff0c7fbcbf5a497b586ef262cecd7f4",
    ]),
    ("lineage", [
        "40d94909ea836ae127a173b2be73cd9c7d56ff5d94270df35cbabe2052862d81",
        "0433be6d95a119af34591e56da447130b999af5c08d870fef5680c777be73315",
        "bf7349e66889c774a748a5793b1aee157e46d4d239b3750dc85928bac2367af2",
        "c4bfc5b627977a2a557f25d68333d8ca727785d2f06ff829b971b5486466f52b",
        "28151a4a462c022c2ada49d4eb76f2c3fe2f40748605c6a059e1c60ad9798daa",
        "b067798ff8ecd1507604a6cbb3b35538be0bceb6bc82b509a0fdcbbdb5122b9f",
        "e581776e6afdbd0eb9720fe38d9d812bbbeba839fdf2e3fc1df4086867ddf24c",
        "7cb3c8bdd719decd5522ecfbd522508da5598fc73ce1019591cc21bd8994f4b8",
    ]),
    ("swarm", [
        "c3cb197c8ef7c15677d0ee7f4bb680e7c8e0ae43e9dd66d80bb3780868f25467",
        "d5b1896872a9ff9f183bf752e066844a2b39edbf7df06d547bf5943a38ced05a",
        "377d9a9796e403a2483d9823521a02624597de1adc15724792a0fbf02966cf52",
        "af899204eae830fb69a71c71743503f51d1659c208768a93035d27ca79921fc2",
        "c3f339e866128bb94dccf57f8aa59a83734a8125c64e065c6f81bf199c030867",
        "1b559fedf861379884b2ea04c7425fd648ad0833af53723629aadee607cef504",
        "2153e06af39d95d8746df7a6a5faff8e06b8968aa5286cb8960546b68ea8ee55",
        "2041cee63590c309dc37495db2f0f67beab66b0560915d7cf5f452eada88738c",
    ]),
    ("dapple", [
        "ebf4e7f5d9079309b50bd23dd2d08725f64d05bbd75bcac18d14a2a4e9e2e445",
        "69c50b0cb562fa8a939a13fd97e8c2e43b30c8cb20adc75d489b421142841aaf",
        "bc7c8c36d115fbce4e941f5994abdf6dce90607b3acef795884d9d917b89e70e",
        "0cb728e63fca91abfe6a2563ff8df64544bd6a805047558cb3cd41bd6299814b",
        "688ca32144a91617c21a41fdcab3ed90f76e588020dbd58ceb342dba247e21e4",
        "6db53e6d6862de0dec6fcad741579d5aeafc3d72932512a404a623abbffef28f",
        "5ffff25cbb91a2af9150f36edede5cef12f4d7b1632b88922325f7f6d336fc51",
        "5106cdfdfa252dfe9439310c7f068670c626da2c37addb54446191e696da7481",
    ]),
    ("genome", [
        "cf5c5944ad41f7b38bc84a698128b815f7377202d5f64ac2a77fe46f586bd3bd",
        "c00639c737710f65e441f5885a27dff7c715e8dd670d3bc21ec54b4d9df8b52c",
        "073e9ce6b8cb1f2016e899de151f50d126bc21e3e1c511552ab118d79b525800",
        "13514d2437e15f55eea11b301a5baa5cbb37be700e335379acb2f45f587956c9",
        "e7072f07ca62bfeedea377c5d7ca08cfada6d8beaac373b5fe6a2e8423f93ce9",
        "5e9ec745d99284db2c4c16734a8d51bdf7e079b296325870d14ec400a93bbc30",
        "c627b1aa0f89a66b0a873405f066b775577931c46edf679c61081ee00821d6e9",
        "194ebe31b9c659a0ddfd5c330356a7cf01f2f8432fcc7a2edf4c7492e0301dce",
    ]),
];

/// (slug, variant, sha256 of the 720x1080 cover RGBA bytes)
/// Captured at the FINAL registry size (511 species): species selection
/// is seed-based (word matching removed per the user's decision); the
/// turing1952 pin keeps its golden species, chaos_gleick1987 takes its
/// seed-chosen species at this registry size.
const COVER_HASHES: &[(&str, u32, &str)] = &[
    ("turing1952", 0, "016385a2fafe811fcec77d5c90d61eb3f8f28986c6f091961edc6b990ebef5f6"),
    ("turing1952", 1, "aa3ce2c00bd5b873f3c78d8943ad4f549348596a85ee3109c00bb27c18b72a31"),
    ("chaos_gleick1987", 0, "08b6956f65fbbe3b5077fe9f7fc1b4648986cd99171ac7c115f42e03f62d8c74"),
];

#[test]
fn engine_output_bytes_are_locked() {
    assert_eq!(
        ENGINE_HASHES.len(),
        engines::CLASSIC.len(),
        "hash table out of sync with the classic species table"
    );
    for (i, meta) in engines::CLASSIC.iter().enumerate() {
        let pal = palette::palette(meta.families[0])
            .unwrap_or_else(|| panic!("palette {} missing for {}", meta.families[0], meta.name));
        let expected = ENGINE_HASHES
            .iter()
            .find(|&&(n, _)| n == meta.name)
            .map(|&(_, ref hs)| hs)
            .unwrap_or_else(|| panic!("{} missing from ENGINE_HASHES", meta.name));
        let mut seen = std::collections::HashSet::new();
        for j in 0..SEEDS as u64 {
            let mut rng = Pcg64::new(0xC0FFEE + i as u64 + j * 1000, 0xBEEF + j);
            let art = engines::render(meta.name, &mut rng, pal)
                .unwrap_or_else(|| panic!("engine {} failed to render", meta.name));
            let img = canvas::pixmap_to_image(&art);
            assert_eq!(
                hex(img.as_raw()),
                expected[j as usize],
                "engine {} output changed at seed {}",
                meta.name,
                j
            );
            seen.insert(hex(img.as_raw()));
        }
        // the lock itself must have teeth: 8 seeds exercise different
        // parameter paths, so they must not all agree
        assert!(
            seen.len() > 1,
            "engine {} renders identically at every seed — the lock covers no variety",
            meta.name
        );
    }
}

#[test]
fn full_cover_pipeline_bytes_are_locked() {
    for &(slug, variant, expected) in COVER_HASHES {
        let b = BOOKS.iter().find(|b| b.slug == slug).unwrap();
        let text = book_text(b.slug);
        let job = CoverJob {
            title: b.title,
            author: b.author,
            year: Some(b.year),
            text: &text,
            variant,
        };
        let (img, _info) = make_cover(&job);
        assert_eq!(hex(img.as_raw()), expected, "cover {} take {} output changed", slug, variant);
    }
}

// (palette-orphan and registry-consistency checks live in tests/registry.rs;
// the router-agreement test went away with the router itself — there is no
// second name table to disagree with any more)

