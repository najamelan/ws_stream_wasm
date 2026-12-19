wasm_bindgen_test_configure!( run_in_browser );



// What's tested:
//
// When the WebSocket constructor throws, connect returns an error instead of throwing.
//
// ✔ An invalid URL (a SyntaxError DOMException) gives WsErr::InvalidUrl.
// ✔ A constructor that throws something else than a DOMException, eg. a TypeError, gives an error.
// ✔ A constructor that throws a value that isn't an Error at all gives an error.
//
// Browsers throw a DOMException, but in some Firefox setups the constructor threw something without the legacy
// numeric `code` (https://github.com/najamelan/ws_stream_wasm/issues/19). To get that here, the tests replace the
// global WebSocket constructor, so they are in their own file and run one after the other.
//
use
{
	wasm_bindgen      :: { JsValue, UnwrapThrowExt } ,
	wasm_bindgen_test :: { *                       } ,
	ws_stream_wasm    :: { *                       } ,
};


const URL: &str = "ws://127.0.0.1:3212";


// Replace the global WebSocket by a constructor with the given body, run connect, and put the real one back.
//
async fn connect_with_constructor( body: &str ) -> Result<(), WsErr>
{
	let global = js_sys::global();
	let key    = JsValue::from_str( "WebSocket" );
	let real   = js_sys::Reflect::get( &global, &key ).expect_throw( "get WebSocket" );
	let fake   = js_sys::Function::new_no_args( body );

	js_sys::Reflect::set( &global, &key, &fake ).expect_throw( "set WebSocket" );

	let res = WsMeta::connect( URL, None ).await;

	js_sys::Reflect::set( &global, &key, &real ).expect_throw( "restore WebSocket" );

	res.map( |_| () )
}



#[ wasm_bindgen_test ]
//
async fn invalid_url()
{
	let res = WsMeta::connect( "ws://127.0.0.1:3212/#fragment", None ).await;

	assert!( matches!(res, Err(WsErr::InvalidUrl { .. })), "{res:?}" );
}


#[ wasm_bindgen_test ]
//
async fn constructor_throws_type_error()
{
	let res = connect_with_constructor( "throw new TypeError( 'not a DOMException' );" ).await;

	assert_eq!( res, Err(WsErr::Unknown("not a DOMException".to_string())) );
}


#[ wasm_bindgen_test ]
//
async fn constructor_throws_string()
{
	let res = connect_with_constructor( "throw 'not an Error';" ).await;

	assert!( matches!( &res, Err( WsErr::Unknown(msg) ) if msg.contains( "not an Error" ) ), "{res:?}" );
}
