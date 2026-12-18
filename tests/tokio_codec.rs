#![ cfg  ( feature = "tokio_io" ) ]
#![ allow( dead_code            ) ]

wasm_bindgen_test_configure!( run_in_browser );



// What's tested:
//
// Tests send to an echo server which just bounces back all data.
//
// ✔ Frame with a BytesCodec and verify that a round trip returns identical data
// ✔ Frame with a LengthDelimitedCodec, including a frame that arrives in many reads
//
use {
	wasm_bindgen::prelude::{ * }             ,
	wasm_bindgen_test::{ *                 } ,
	ws_stream_wasm::   { *                 } ,
	log::              { *                 } ,
	rand_xoshiro::     { *                 } ,
	rand::             {  Rng, SeedableRng } ,
	tokio_util::{
		codec::{ BytesCodec, Framed, LengthDelimitedCodec },
	},
	bytes::{ Bytes },
	futures::{
		stream::{ StreamExt },
		sink::SinkExt,
	},
	async_io_stream::{ IoStream },
	// web_sys               :: { console::log_1 as dbg               } ,
};


const URL: &str = "ws://127.0.0.1:3212";


async fn connect() -> (WsMeta, IoStream< WsStreamIo, Vec<u8> >)
{
	let (ws, wsio) = WsMeta::connect( URL, None ).await.expect_throw( "Could not create websocket" );

	( ws, wsio.into_io() )
}



// Verify that a round trip to an echo server generates identical data.
//
#[ wasm_bindgen_test( async ) ]
//
async fn data_integrity()
{
	// It's normal for this to fail, since different tests run in the same module and we can only
	// set the logger once. Since we don't know which test runs first, we ignore the Result.
	// Logging will only show up in the browser, not in wasm-pack test --headless.
	//
	let _ = console_log::init_with_level( Level::Trace );
	info!( "starting test: data_integrity" );
	let     big_size = 10240;
	let mut random   = vec![0u8; big_size];
	let mut rng      = Xoshiro256Plus::from_seed( [
		1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 3, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0,
	]);

	rng.fill_bytes( &mut random );


	let dataset: Vec<(&str, usize, Bytes)> = vec!
	[
		( "basic", 18, Bytes::from_static(b"Hello from browser") ),

		// 20 random bytes, not valid unicode
		//
		(
			"random bytes",
			20,
			Bytes::from( vec!
			[
				72, 31, 238, 236, 85, 240, 197, 235, 149, 238, 245, 206, 227, 201, 139, 63, 173, 214, 158, 134,
			]),
		),

		// Test with something big:
		//
		( "big random", big_size, Bytes::from(random) ),
	];


	for data in dataset
	{
		echo( data.0, data.1, data.2 ).await;
	}
}



// Send data to an echo server and verify that what returns is exactly the same
//
async fn echo( name: &str, size: usize, data: Bytes )
{
	info!( "   Enter echo: {name}" );
	let (_ws   , wsio  ) = connect().await;
	let (mut tx, mut rx) = Framed::new( wsio, BytesCodec::new() ).split();

	tx.send( data.clone() ).await.expect_throw( "Failed to write to websocket" );

	let mut result: Vec<u8> = Vec::new();


	while result.len() < size
	{
		let msg = rx.next().await.expect_throw( "read message" );
		let buf: &[u8] = msg.as_ref().expect_throw( "msg.as_ref()" );

		result.extend_from_slice(buf);
	}


	assert_eq!( &data, &Bytes::from(result) );

	tx.close().await.expect_throw( "close" );
}



//////////////////////////////
// With LengthDelimitedCodec //
//////////////////////////////
// Verify that a round trip to an echo server generates identical frames, including a big (4MB) one
// that arrives in many reads.
//
#[ wasm_bindgen_test( async ) ]
//
async fn data_integrity_length_delimited()
{
	// It's normal for this to fail, since different tests run in the same module and we can only
	// set the logger once. Since we don't know which test runs first, we ignore the Result.
	// Logging will only show up in the browser, not in wasm-pack test --headless.
	//
	let _ = console_log::init_with_level( Level::Trace );
	info!( "starting test: data_integrity_length_delimited" );
	let big    : Vec<u8> = (0..4_096_000_u32).map( |i| (i % 251) as u8 ).collect();
	let dataset: Vec<Bytes> = vec!
	[
		Bytes::from_static( b"Hello length delimited - basic" ) ,
		Bytes::from       ( big                               ) ,
	];

	for data in dataset
	{
		echo_length_delimited( data ).await;
	}
}



// Send data to an echo server and verify that what returns is exactly the same
//
async fn echo_length_delimited( data: Bytes )
{
	info!( "   Enter echo_length_delimited: {} bytes", data.len() );
	let (_ws, wsio)      = connect().await;
	let codec            = LengthDelimitedCodec::builder().max_frame_length( 8 * 1024 * 1024 ).new_codec();
	let (mut tx, mut rx) = Framed::new( wsio, codec ).split();

	tx.send( data.clone() ).await.expect_throw( "Failed to write to websocket" );

	let msg = rx.next().await.expect_throw( "read message" ).expect_throw( "msg" );

	assert_eq!( data, msg.freeze() );

	tx.close().await.expect_throw( "close" );
}
