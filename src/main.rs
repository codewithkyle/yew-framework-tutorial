use yew::prelude::*;
use serde::Deserialize;
use gloo_net::http::Request;

#[derive(Properties, PartialEq)]
struct VideoDetailsProps {
    video: Video,
}

#[component]
fn VideoDetails(VideoDetailsProps { video }: &VideoDetailsProps) -> Html {
    html! {
    <div>
        <h3 class={"font-bold text-center text-xl mb-2 mt-8"}>{&*video.title}</h3>
        <img class={"mx-auto"} src="https://placehold.co/640x360.png?text=Video+Player+Placeholder" alt="video thumbnail" />
    </div>
    }
}

#[derive(Properties, PartialEq)]
struct VideoListProps {
    videos: Vec<Video>,
    on_click: Callback<Video>,
}

#[component]
fn VideoLists(VideoListProps { videos, on_click }: &VideoListProps) -> Html {
    let on_select = |video: &Video| {
        let on_click = on_click.clone();
        let video = video.clone();
        Callback::from(move |_| {
            on_click.emit(video.clone());
        })
    };
    html! {
        for video in videos {
            <button class={"h-12 mx-auto px-4 rounded block mb-1 hover:bg-slate-400/10 active:bg-slate-400/15 transition-all"} key={video.id} onclick={on_select(video)}>{format!("{}: {}", video.speaker, video.title)}</button>
        }
    }
}

#[derive(Clone, PartialEq, Deserialize)]
struct Video {
    id: usize,
    title: AttrValue,
    speaker: AttrValue,
    url: AttrValue,
}

#[component]
fn App() -> Html {
    let videos = use_state(|| vec![]);
    {
        let videos = videos.clone();
        use_effect_with((), move |_| {
            let videos = videos.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let fetched_videos: Vec<Video> = Request::get("/tutorial/data.json")
                    .send()
                    .await
                    .unwrap()
                    .json()
                    .await
                    .unwrap();
                videos.set(fetched_videos);
            });
            || ()
        });
    }
    let selected_video = use_state(|| None);
    let on_video_select = {
        let selected_video = selected_video.clone();
        Callback::from(move |video: Video| {
            selected_video.set(Some(video))
        })
    };

    html! {
        <>
            <h1 class={"text-center text-2xl font-bold mb-8"}>{ "RustConf Explorer" }</h1>
            <div class={"text-center"}>
                <h3 class={"text-lg font-bold mb-2"}>{"Videos to watch"}</h3>
                <VideoLists videos={(*videos).clone()} on_click={on_video_select} />
            </div>
            if let Some(video) = &*selected_video {
                <VideoDetails video={video.clone()} />
            }
        </>
    }
}

fn main() {
    yew::Renderer::<App>::new().render();
}