//! Opinion Map screen shell; network work stays in the API adapter and visual
//! pieces in detail sheets.
use {
  crate::{
    api,
    components::map::{MapBubble, MapBubbleData, MapBubbleState},
    types::{IssueHeader, OpinionMapGroup, OpinionMapIntersection, OpinionMapResponse, Screen},
  },
  leptos::{
    prelude::{IsDisposed, *},
    task::spawn_local,
  },
};

#[derive(Clone, Debug)]
enum MapState {
  Loading,
  Failed,
  Ready(OpinionMapResponse),
}

/// The last successful opinion map per issue. Spec 6-2: when a refetch fails the
/// map keeps showing the last good result instead of the unavailable state.
#[derive(Clone, Copy)]
pub struct SharedOpinionMap(pub RwSignal<Option<(i64, u32, bool, OpinionMapResponse)>>);

impl SharedOpinionMap {
  pub fn from_context() -> Self { use_context::<Self>().unwrap_or_else(|| Self(RwSignal::new(None))) }

  pub fn remember(self, article_id: i64, session: u32, authenticated: bool, map: OpinionMapResponse) {
    self.0.set(Some((article_id, session, authenticated, map)));
  }

  pub fn last_for(self, article_id: i64, session: u32, authenticated: bool) -> Option<OpinionMapResponse> {
    self.0.with_untracked(|slot| {
      slot.as_ref().filter(|(id, epoch, signed_in, _)| (*id,*epoch,*signed_in) == (article_id,session,authenticated))
        .map(|(_,_,_,map)| map.clone())
    })
  }
}

#[derive(Clone, Copy)]
struct MapViewSignals {
  map:                RwSignal<MapState>,
  header:             RwSignal<Option<IssueHeader>>,
  retry:              RwSignal<u32>,
  selected_article:   RwSignal<Option<crate::types::Article>>,
  token:              RwSignal<Option<String>>,
  issue_id:           RwSignal<Option<i64>>,
  selected_group:     RwSignal<Option<String>>,
  common:             RwSignal<bool>,
  pair_a:             RwSignal<Option<String>>,
  pair_b:             RwSignal<Option<String>>,
  intersection:       RwSignal<Option<OpinionMapIntersection>>,
  help_open:          RwSignal<bool>,
  correction_open:    RwSignal<bool>,
  correction_done:    RwSignal<bool>,
  correction_error:   RwSignal<String>,
  correction_pending: RwSignal<bool>,
  requested_group:    RwSignal<String>,
}

#[derive(Clone)]
struct MapActions {
  on_bubble:     Callback<OpinionMapGroup>,
  load_pair:     Callback<(String, String, u32)>,
  show_comments: Callback<Option<String>>,
  on_navigate:   Callback<Screen>,
  save_control:  Option<crate::screens::issue_tabs::IssueSaveControl>,
}

struct CorrectionContext {
  group:     OpinionMapGroup,
  groups:    Vec<OpinionMapGroup>,
  requested: RwSignal<String>,
  token:     RwSignal<Option<String>>,
  open:      RwSignal<bool>,
  done:      RwSignal<bool>,
  error:     RwSignal<String>,
  pending:   RwSignal<bool>,
}

fn correction_sheet(context: CorrectionContext) -> AnyView {
  let CorrectionContext {
    group,
    groups,
    requested,
    token,
    open,
    done,
    error,
    pending,
  } = context;
  let comment_id = group.my_comment.as_ref().map(|comment| comment.id);
  let submit = Callback::new(move |target: Option<String>| {
    let Some(id) = comment_id else {
      return;
    };
    let Some(auth) = token.get_untracked() else {
      error.set("로그인해 주세요.".into());
      return;
    };
    pending.set(true);
    error.set(String::new());
    spawn_local(async move {
      match api::request_opinion_correction(id, target.as_deref(), &auth).await {
        Ok(()) => {
          pending.set(false);
          open.set(false);
          done.set(true);
        },
        Err(message) => {
          pending.set(false);
          error.set(message);
        },
      }
    });
  });
  let close = Callback::new(move |()| open.set(false));
  view! {
        <crate::screens::opinion_map_detail::CorrectionSheet group=group groups=groups requested=requested pending=pending on_submit=submit on_close=close/>
        <Show when=move || pending.get()><p class="map-feedback" role="status">"요청을 보내고 있어요"</p></Show>
        <Show when=move || !error.get().is_empty()><p class="map-feedback" role="alert">{move || error.get()}</p></Show>
    }.into_any()
}

#[cfg(debug_assertions)]
fn fixture_view(
  fixture: crate::debug::OpinionMapFixture,
  screen: RwSignal<Screen>,
  group_filter: RwSignal<Option<String>>,
) -> AnyView {
  use crate::screens::opinion_map_fixtures::response;
  if fixture == crate::debug::OpinionMapFixture::Loading {
    let data = response(crate::debug::OpinionMapFixture::Default);
    return view! { <section class="opinion-map-page">
            <crate::components::issue_header::IssueHeaderView header=data.header/>
            <crate::screens::issue_tabs::IssueTabs active=Screen::OpinionMap on_navigate=Callback::new(move |target| screen.set(target))
                on_back=Callback::new(move |()| screen.set(Screen::Home)) save=Some(fixture_save_control(screen))/>
            <div class="map-bubbles is-ring is-loading" aria-hidden="true">
                {(0..5).map(|index| {
                    let (x, y) = ring_center(index, 5);
                    view! { <span class="map-placeholder-bubble" style=format!("left:{x:.1}px;top:{y:.1}px;width:96px;height:96px")></span> }
                }).collect_view()}
                <span class="map-placeholder-bubble is-issue"
                    style=format!("left:{:.1}px;top:{:.1}px;width:120px;height:120px", CANVAS_W / 2.0, CANVAS_H / 2.0)></span>
            </div>
            <p class="map-loading-text" role="status">"의견을 이유별로 묶는 중이에요"</p>
        </section> }.into_any();
  }
  let mut data = response(fixture);
  let details = matches!(
    fixture,
    crate::debug::OpinionMapFixture::GroupDetail
      | crate::debug::OpinionMapFixture::Correction
      | crate::debug::OpinionMapFixture::CorrectionDone
  );
  let help = fixture == crate::debug::OpinionMapFixture::HowToRead;
  let common = matches!(
    fixture,
    crate::debug::OpinionMapFixture::CommonYes | crate::debug::OpinionMapFixture::CommonNo
  );
  let group = details.then(|| data.groups.get(1).cloned()).flatten();
  let intersection = if common {
    Some(OpinionMapIntersection {
      group_a:       "대기질·건강".into(),
      group_b:       "도로 혼잡".into(),
      common_points: if fixture == crate::debug::OpinionMapFixture::CommonYes {
        vec![
          "주민의 건강과 이동을 함께 고려해야 해요.".into(),
          "시행 전 충분한 근거가 필요해요.".into(),
          "대안과 시행 시기를 함께 검토해야 해요.".into(),
        ]
      } else {
        vec![]
      },
      divergence:    "대기질 개선을 먼저 볼지, 교통 흐름을 먼저 볼지 의견이 달라요.".into(),
      page:          1,
      pages:         2,
      none:          fixture == crate::debug::OpinionMapFixture::CommonNo,
    })
  } else {
    None
  };
  if fixture == crate::debug::OpinionMapFixture::CorrectionDone {
    data.cached = true;
  }
  let header = RwSignal::new(Some(data.header.clone()));
  let map = RwSignal::new(MapState::Ready(data));
  let selected_group = RwSignal::new(group.map(|item| item.id));
  // Figma 8010:5497 shows the 상권 영향 × 기타 pair with the empty-intersection copy.
  let (fixture_pair_a, fixture_pair_b) = if fixture == crate::debug::OpinionMapFixture::CommonNo {
    ("상권 영향", "기타")
  } else {
    ("대기질·건강", "도로 혼잡")
  };
  let pair_a = RwSignal::new(common.then(|| fixture_pair_a.into()));
  let pair_b = RwSignal::new(common.then(|| fixture_pair_b.into()));
  let intersection_state = RwSignal::new(intersection);
  let group_filter_action = group_filter;
  let screen_action = screen;
  let actions = MapActions {
    on_bubble:     Callback::new(move |group: OpinionMapGroup| selected_group.set(Some(group.id))),
    load_pair:     Callback::new(move |(_a, _b, page)| {
      intersection_state.update(|current| {
        if let Some(data) = current {
          data.page = page;
        }
      });
    }),
    show_comments: Callback::new(move |name| {
      group_filter_action.set(name);
      screen_action.set(Screen::Comments);
    }),
    on_navigate:   Callback::new(move |target| {
      if target != Screen::Comments {
        group_filter.set(None);
      }
      screen.set(target);
    }),
    save_control:  Some(fixture_save_control(screen)),
  };
  render_page(
    MapViewSignals {
      map,
      header,
      retry: RwSignal::new(0),
      selected_article: RwSignal::new(None),
      token: RwSignal::new(None),
      issue_id: RwSignal::new(None),
      selected_group,
      common: RwSignal::new(common),
      pair_a,
      pair_b,
      intersection: intersection_state,
      help_open: RwSignal::new(help),
      correction_open: RwSignal::new(fixture == crate::debug::OpinionMapFixture::Correction),
      correction_done: RwSignal::new(fixture == crate::debug::OpinionMapFixture::CorrectionDone),
      correction_error: RwSignal::new(String::new()),
      correction_pending: RwSignal::new(false),
      requested_group: RwSignal::new(String::new()),
    },
    actions,
  )
}


// ── Bubble canvas ring layout (Figma 8010:946) ─────────────────────
// The issue bubble sits at the canvas centre and each bundle is placed on a
// circle around it. Diameters come from the share; the ring radius is fixed so
// 3–6 bundles never overlap or clip inside the 353×380 content box.
pub(super) const CANVAS_W: f32 = 353.0;
pub(super) const CANVAS_H: f32 = 380.0;
pub(super) const RING_RADIUS: f32 = 118.0;

/// Centre of ring slot `index` of `count`, starting at the top and going
/// clockwise. `count` is clamped to at least 1.
pub(super) fn ring_center(index: usize, count: usize) -> (f32, f32) {
  let count = count.max(1) as f32;
  let angle = -std::f32::consts::FRAC_PI_2 + index as f32 * (std::f32::consts::TAU / count);
  (
    CANVAS_W / 2.0 + RING_RADIUS * angle.cos(),
    CANVAS_H / 2.0 + RING_RADIUS * angle.sin(),
  )
}

// Figma 8010:5497 bubble sizes, measured from get_figma_data (diameter in px at a share, min 72).
#[allow(dead_code)]
const DIAMETER_POINTS: [(u32, f32); 5] = [(8, 72.0), (13, 92.0), (21, 112.0), (25, 126.0), (33, 150.0)];

/// Bubble diameter for a share, piecewise-linear through the measured Figma sizes and clamped at both ends.
#[allow(dead_code)]
pub(super) fn bubble_diameter(percent: u32) -> u16 {
  let first = DIAMETER_POINTS[0];
  let last = DIAMETER_POINTS[DIAMETER_POINTS.len() - 1];
  if percent <= first.0 {
    return first.1 as u16;
  }
  if percent >= last.0 {
    return last.1 as u16;
  }
  for pair in DIAMETER_POINTS.windows(2) {
    let (lo_share, lo_size) = pair[0];
    let (hi_share, hi_size) = pair[1];
    if percent <= hi_share {
      let t = (percent - lo_share) as f32 / (hi_share - lo_share) as f32;
      return (lo_size + t * (hi_size - lo_size)).round() as u16;
    }
  }
  last.1 as u16
}

/// Ring fallback (more than five groups): capped so six bundles still fit on the ring.
#[allow(dead_code)]
pub(super) fn ring_diameter(percent: u32) -> u16 {
  bubble_diameter(percent).min(114)
}

/// Figma 8010:5497 slot centres by share rank (rank 0 = largest), from the frame's bubble positions.
#[allow(dead_code)]
pub(super) const SLOT_CENTERS: [(f32, f32); 5] = [(85.0, 90.0), (275.0, 95.0), (80.0, 270.0), (280.0, 265.0), (180.0, 330.0)];
/// Centre of the issue bubble in the frame (8010:5523).
pub(super) const ISSUE_CENTER: (f32, f32) = (178.0, 195.0);
/// Issue 10051 is the AI 부정행위 briefing. Its centre bubble carries a short
/// two-line label instead of the long issue title (booth precedent:
/// `booth/content.rs` `MAP_CENTER_LABEL`); newer issues keep their title.
const AI_CHEATING_ISSUE_ID: i64 = 10051;
const AI_CHEATING_CENTER_LABEL: &str = "AI 부정\n행위";

#[allow(dead_code)]
pub(super) fn slot_center(rank: usize) -> (f32, f32) {
  SLOT_CENTERS[rank.min(SLOT_CENTERS.len() - 1)]
}

/// Share rank of each group (0 = largest share; ties go to the earlier group), so the largest bubble takes slot 0.
#[allow(dead_code)]
pub(super) fn share_ranks(percents: &[u32]) -> Vec<usize> {
  percents
    .iter()
    .enumerate()
    .map(|(index, &share)| {
      percents
        .iter()
        .enumerate()
        .filter(|&(other, &other_share)| other_share > share || (other_share == share && other < index))
        .count()
    })
    .collect()
}

#[component]
pub fn OpinionMap(
  screen: RwSignal<Screen>,
  token: RwSignal<Option<String>>,
  selected: RwSignal<Option<crate::types::Article>>,
  group_filter: RwSignal<Option<String>>,
  saved: RwSignal<super::home::SavedState>,
  #[prop(optional)] login_return_to: Option<RwSignal<Option<Screen>>>,
) -> impl IntoView {
  #[cfg(debug_assertions)]
  if let Some(fixture) = crate::debug::frame_from_query().and_then(crate::debug::DebugFrame::opinion_map_fixture) {
    return fixture_view(fixture, screen, group_filter);
  }
  let map = RwSignal::new(MapState::Loading);
  let header = RwSignal::new(None::<IssueHeader>);
  let retry = RwSignal::new(0_u32);
  let generation = RwSignal::new(0_u64);
  let selected_group = RwSignal::new(None::<String>);
  let common = RwSignal::new(false);
  let pair_a = RwSignal::new(None::<String>);
  let pair_b = RwSignal::new(None::<String>);
  let intersection = RwSignal::new(None::<OpinionMapIntersection>);
  let help_open = RwSignal::new(false);
  let correction_open = RwSignal::new(false);
  let correction_done = RwSignal::new(false);
  let correction_error = RwSignal::new(String::new());
  let correction_pending = RwSignal::new(false);
  let requested_group = RwSignal::new(String::new());
  let issue_id = RwSignal::new(None::<i64>);
  let issue_id_error = RwSignal::new(String::new());
  let lookup = RwSignal::new(crate::screens::issue_tabs::IssueLookupStatus::Loading);
  let issue_generation = RwSignal::new(0_u64);

  // One shared lookup path backs both the initial effect and the explicit
  // retry surfaced by the save control; its own generation means retrying it
  // never cancels the opinion-map request below.
  // Spec 4-1: the issue lookup reads the feed shared by the three tabs.
  let shared = super::issue_share::SharedIssueFeed::from_context();
  let shared_map = SharedOpinionMap::from_context();
  let lookup_issue = Callback::new(move |()| {
    issue_generation.update(|value| *value = value.wrapping_add(1));
    let run = issue_generation.get_untracked();
    let Some(article) = selected.get_untracked() else {
      issue_id.set(None);
      lookup.set(crate::screens::issue_tabs::IssueLookupStatus::Failed);
      issue_id_error.set("이슈를 먼저 선택해 주세요.".into());
      return;
    };
    let auth = token.get_untracked();
    lookup.set(crate::screens::issue_tabs::IssueLookupStatus::Loading);
    issue_id.set(None);
    issue_id_error.set(String::new());
    let header_article_id = article.id;
    let ticket = crate::screens::issue_tabs::IssueLookupTicket::new(
      run,
      header_article_id,
      crate::session::generation(),
      auth.clone(),
    );
    spawn_local(async move {
      match super::issue_share::issues_for_article(shared, header_article_id, auth.as_deref()).await {
        Ok(items) => {
          if lookup.is_disposed() {
            return;
          }
          if !ticket.still_owns(
            issue_generation.get_untracked(),
            selected.get_untracked().map(|article| article.id),
            crate::session::generation(),
            token.get_untracked().as_deref(),
          ) {
            return;
          }
          let resolved_issue_id = super::home::issue_id_for_article(&items, header_article_id);
          let issue = items.into_iter().find(|issue| {
            issue
              .articles
              .iter()
              .any(|item| item.id == header_article_id)
          });
          match (resolved_issue_id, issue) {
            (Some(issue_id_value), Some(issue)) => {
              issue_id.set(Some(issue_id_value));
              lookup.set(crate::screens::issue_tabs::IssueLookupStatus::Ready);
              header.set(Some(IssueHeader {
                title:        issue.title,
                category:     issue.category,
                updated_at:   issue.updated_at,
                source_count: issue.articles.len() as u32,
              }));
            },
            _ => {
              issue_id.set(None);
              lookup.set(crate::screens::issue_tabs::IssueLookupStatus::Failed);
              issue_id_error.set("이 이슈 저장 정보를 불러오지 못했어요.".into());
            },
          }
        },
        Err(message)
          if !lookup.is_disposed()
            && ticket.still_owns(
              issue_generation.get_untracked(),
              selected.get_untracked().map(|article| article.id),
              crate::session::generation(),
              token.get_untracked().as_deref(),
            ) =>
        {
          issue_id.set(None);
          lookup.set(crate::screens::issue_tabs::IssueLookupStatus::Failed);
          issue_id_error.set(message);
        },
        Err(_) => {},
      }
    });
  });

  Effect::new(move |_| {
    let _ = retry.get();
    let article = selected.get();
    let auth = token.get();
    generation.update(|value| *value = value.wrapping_add(1));
    let run = generation.get_untracked();
    map.set(MapState::Loading);
    header.set(None);
    let Some(article) = article else {
      map.set(MapState::Failed);
      lookup_issue.run(());
      return;
    };
    lookup_issue.run(());
    let map_header = header;
    let session = crate::session::generation();
    spawn_local(async move {
      let result = api::fetch_opinion_map(article.id, auth.as_deref(), 0).await;
      if generation.is_disposed() || generation.get_untracked() != run || crate::session::generation() != session { return; }
      match result {
        Ok(result) => {
          map_header.set(Some(result.header.clone()));
          shared_map.remember(article.id, session, auth.is_some(), result.clone());
          map.set(MapState::Ready(result));
        },
        // Spec 6-2: a failed refetch keeps the last successful map for this issue.
        Err(err) if err.status == 0 || err.status >= 500 => match shared_map.last_for(article.id, session, auth.is_some()) {
          Some(last) => map.set(MapState::Ready(last)),
          None => map.set(MapState::Failed),
        },
        Err(_) => { shared_map.0.set(None); map.set(MapState::Failed); },
      }
    });
  });

  let load_pair = Callback::new(move |(a, b, page): (String, String, u32)| {
    let article = selected.get_untracked().map(|item| item.id);
    let auth = token.get_untracked();
    intersection.set(None);
    if let Some(article_id) = article {
      spawn_local(async move {
        if let Ok(result) = api::fetch_opinion_intersection(article_id, &a, &b, page, auth.as_deref()).await {
          intersection.set(Some(result));
        }
      });
    }
  });
  let on_bubble = Callback::new(move |group: OpinionMapGroup| {
    if common.get_untracked() {
      if pair_a.get_untracked().is_none() || pair_b.get_untracked().is_some() {
        pair_a.set(Some(group.name));
        pair_b.set(None);
        intersection.set(None);
      } else if pair_a.get_untracked().as_deref() != Some(group.name.as_str()) {
        let first = pair_a.get_untracked().unwrap_or_default();
        pair_b.set(Some(group.name.clone()));
        load_pair.run((first, group.name, 1));
      }
    } else {
      crate::events::log(Screen::OpinionMap, "group", group.name.clone());
      selected_group.set(Some(group.id));
    }
  });
  let show_comments = Callback::new(move |name| {
    group_filter.set(name);
    screen.set(Screen::Comments);
  });
  let on_navigate = Callback::new(move |target| {
    if target != Screen::Comments {
      group_filter.set(None);
    }
    screen.set(target);
  });
  // Demo refresh: poll every 3 seconds while the map is being built and every
  // 15 seconds once a ready map is on screen.
  {
    let alive = RwSignal::new(true);
    on_cleanup(move || alive.set(false));
    if let Some(window) = web_sys::window() {
      let alive_for_timer = alive;
      let mut ticks = 0u8;
      let timer = wasm_bindgen::closure::Closure::<dyn FnMut()>::new(move || {
        if !alive_for_timer.get_untracked() { return; }
        let ready = matches!(map.get_untracked(), MapState::Ready(_));
        if ready {
          ticks = ticks.saturating_add(1);
          if ticks < 5 { return; }
        }
        ticks = 0;
        retry.update(|value| *value = value.wrapping_add(1));
      });
      let _ = window.set_interval_with_callback_and_timeout_and_arguments_0(
        wasm_bindgen::JsCast::unchecked_ref(timer.as_ref()), 3_000);
      timer.forget();
    }
  }
  let save_control = crate::screens::issue_tabs::IssueSaveControl {
    saved,
    issue_id,
    token,
    screen,
    on_login: Callback::new(move |()| {
      if let Some(destination) = login_return_to {
        destination.set(Some(Screen::OpinionMap));
      }
      screen.set(Screen::Login);
    }),
    error: issue_id_error,
    debug_saved: None,
    lookup,
    on_retry_lookup: lookup_issue,
  };
  render_page(
    MapViewSignals {
      map,
      header,
      retry,
      selected_article: selected,
      token,
      issue_id,
      selected_group,
      common,
      pair_a,
      pair_b,
      intersection,
      help_open,
      correction_open,
      correction_done,
      correction_error,
      correction_pending,
      requested_group,
    },
    MapActions {
      on_bubble,
      load_pair,
      show_comments,
      on_navigate,
      save_control: Some(save_control),
    },
  )
}

#[cfg(debug_assertions)]
fn fixture_save_control(screen: RwSignal<Screen>) -> crate::screens::issue_tabs::IssueSaveControl {
  crate::screens::issue_tabs::IssueSaveControl {
    saved: RwSignal::new(super::home::SavedState::default()),
    issue_id: RwSignal::new(Some(90)),
    token: RwSignal::new(None),
    screen,
    on_login: Callback::new(move |()| screen.set(Screen::Login)),
    error: RwSignal::new(String::new()),
    debug_saved: Some(RwSignal::new(false)),
    lookup: RwSignal::new(crate::screens::issue_tabs::IssueLookupStatus::Ready),
    on_retry_lookup: Callback::new(|()| {}),
  }
}

fn render_page(state: MapViewSignals, actions: MapActions) -> AnyView {
  let MapViewSignals {
    map,
    header,
    retry,
    selected_article,
    token,
    issue_id,
    selected_group,
    common,
    pair_a,
    pair_b,
    intersection,
    help_open,
    correction_open,
    correction_done,
    correction_error,
    correction_pending,
    requested_group,
  } = state;
  let MapActions {
    on_bubble,
    load_pair,
    show_comments,
    on_navigate,
    save_control,
  } = actions;
  let response = move || {
    map.with(|state| match state {
      MapState::Ready(data) => Some(data.clone()),
      _ => None,
    })
  };
  let groups = move || response().map(|data| data.groups).unwrap_or_default();
  let update_intersection = move |group_a: String, group_b: String, page: u32| load_pair.run((group_a, group_b, page));
  // MVP tier 2 (6-4): the '공통 교차점 보기' switch lives inside the bubble detail
  // sheet (Figma 8010:977) and repeats in the comparison result sheet (8010:5443), so
  // the map keeps no toggle row of its own. Turning it on closes the sheet that asked
  // for it, letting the reader pick the two bubbles on the map.
  let toggle_common = Callback::new(move |()| {
    common.update(|value| *value = !*value);
    if common.get_untracked() {
      selected_group.set(None);
    }
    pair_a.set(None);
    pair_b.set(None);
    intersection.set(None);
  });
  view! { <section class="opinion-map-page" aria-label="의견 지도">
        {move || if let Some(data) = response() {
            view! { <crate::components::issue_header::IssueHeaderView header=data.header/> }.into_any()
        } else if let Some(issue_header) = header.get() {
            view! { <crate::components::issue_header::IssueHeaderView header=issue_header/> }.into_any()
        } else {
            view! { <header class="opinion-issue-header"><p class="eyebrow">"이슈"</p><h1>{selected_article.get().map(|item| item.title).unwrap_or_default()}</h1></header> }.into_any()
        }}
        <crate::components::step_bar::StepBar step=4
            on_back=Callback::new(move |()| on_navigate.run(Screen::Home))/>
        <crate::screens::issue_tabs::IssueTabs active=Screen::OpinionMap on_navigate=on_navigate save=save_control/>
        {move || match map.get() {
            MapState::Loading => view! { <>
                // Figma 8010:1028: 로딩 상태도 같은 원형 배치의 회색 버블로 보여 준다.
                <div class="map-bubbles is-ring is-loading" aria-hidden="true">
                    {(0..5).map(|index| {
                        let (x, y) = ring_center(index, 5);
                        view! { <span class="map-placeholder-bubble" style=format!("left:{x:.1}px;top:{y:.1}px;width:96px;height:96px")></span> }
                    }).collect_view()}
                    <span class="map-placeholder-bubble is-issue"
                        style=format!("left:{:.1}px;top:{:.1}px;width:120px;height:120px", CANVAS_W / 2.0, CANVAS_H / 2.0)></span>
                </div>
                <p class="map-loading-text" role="status">"의견을 이유별로 묶는 중이에요"</p>
                <p class="map-caption">"버블 크기는 댓글 비중이에요. 눌러서 왜 그렇게 생각하는지 살펴보세요."</p>
                // MVP F: the disclaimer and update time stay visible while the
                // map is being built (Figma 8010:1028). The comment count is not
                // known yet, so it is omitted rather than guessed.
                <p class="map-footer">{header.get().map(|h| format!(
                    "이 이슈 댓글 기준 · 전체 여론이 아니에요 · {} 업데이트",
                    crate::components::issue_header::issue_update_label(h.updated_at)
                )).unwrap_or_else(|| "전체 여론이 아니에요".to_owned())}</p>
            </> }.into_any(),
            MapState::Failed => view! { <section class="map-unavailable" role="status"><p>"의견 지도를 불러오지 못했어요"</p>
                <button type="button" on:click=move |_| retry.update(|n| *n = n.wrapping_add(1))>"다시 시도"</button></section> }.into_any(),
            MapState::Ready(data) if data.state == "insufficient" => view! { <>
                <section class="map-shortage">
                    // Figma 8010:5684: the 6-9 state shows the character above the progress copy.
                    <img class="map-shortage-character" src="public/brand/character-pout.png" alt=""/>
                    <p class="map-shortage-count">{format!("이 이슈 댓글 {}개", data.public_comment_count)}</p>
                    <h2>"아직 의견이 모이는 중이에요"</h2><p>"댓글이 15개 모이면 이유별로 묶어서 보여드릴게요"</p>
                    <div class="map-progress-label"><span>"지도까지"</span><strong>{format!("{} / 15", data.public_comment_count)}</strong></div>
                    <progress max="15" value=data.public_comment_count></progress>
                </section>
                <h2 class="map-section-title">"지금까지 남겨진 의견"</h2>
                <div class="map-shortage-comments">{data.comments.into_iter().map(|comment| view! { <article class="map-comment-card">{comment.body}</article> }).collect_view()}</div>
                // D12: 저댓글 상태는 화면을 유지하고 문구만 8010:5684에 맞춘다.
                <button type="button" class="map-primary" on:click=move |_| {
                    show_comments.run(None);
                    // Spec 6-9 · QA K-05: the comment composer takes focus once the comments tab is shown.
                    crate::components::toast::after(50, || {
                        if let Some(input) = web_sys::window()
                            .and_then(|window| window.document())
                            .and_then(|document| document.get_element_by_id("composer-textarea"))
                            .and_then(|element| wasm_bindgen::JsCast::dyn_into::<web_sys::HtmlElement>(element).ok())
                        {
                            let _ = input.focus();
                        }
                    });
                }>"내 의견으로 지도 앞당기기"</button>
            </> }.into_any(),
            MapState::Ready(data) if data.state == "unavailable" => view! { <section class="map-unavailable" role="status"><p>"의견을 이유별로 묶지 못했어요"</p><p>"분류 결과를 만들지 못했어요. 잠시 뒤 다시 시도해 주세요."</p>
                <button type="button" on:click=move |_| retry.update(|n| *n = n.wrapping_add(1))>"다시 시도"</button></section> }.into_any(),
            MapState::Ready(data) => {
                let count = data.public_comment_count;
                // MVP F: the centre bubble is the issue itself.
                let issue_title = data.header.title.clone();
                let data_groups = data.groups.clone();
                let common_ground = data.common_ground.clone();
                let data_intersections = data.intersections.clone();
                let summary_text = match data_groups.iter().find(|group| group.mine) {
                    Some(group) => format!("내 의견은 ‘{}’ 묶음에 들어갔어요", group.name),
                    None => format!("이 이슈 댓글 {count}개를 이유별로 묶었어요"),
                };
                // Demo physics layout (booth flow) instead of the fixed Figma ring.
                let shares: Vec<f64> = data_groups.iter().map(|group| f64::from(group.percent)).collect();
                let nodes = crate::booth::flow::layout_bubbles(&shares, f64::from(CANVAS_W), f64::from(CANVAS_H));
                let positions: Vec<(String, f32, f32, f32)> = data_groups.iter().zip(nodes.iter())
                    .map(|(group, node)| (group.name.clone(), (node.x - node.d / 2.0) as f32, (node.y - node.d / 2.0) as f32, node.d as f32))
                    .collect();
                let line_positions = positions.clone();
                let line_intersections = data_intersections.clone();
                let first_pair = data_intersections.first().cloned();
                view! { <>
                    <div class="map-title-row"><p class="map-summary">{summary_text}</p>
                        <button type="button" class="map-help-button" aria-label="지도 읽는 법" on:click=move |_| help_open.set(true)>"ⓘ"</button></div>
                    // Demo: the 공통 교차점 switch is always above the map.
                    <div class="map-cross-toggle-row">
                        <span>"공통 교차점 보기"</span>
                        <input type="checkbox" role="switch" aria-label="공통 교차점 보기" prop:checked=move || common.get()
                            on:change=move |event| {
                                let on = event_target_checked(&event);
                                crate::events::log(Screen::OpinionMap, "cross", if on { "on" } else { "off" });
                                common.set(on);
                                pair_a.set(None);
                                pair_b.set(None);
                                intersection.set(None);
                                if on {
                                    if let Some(pair) = first_pair.clone() {
                                        pair_a.set(Some(pair.group_a.clone()));
                                        pair_b.set(Some(pair.group_b.clone()));
                                        load_pair.run((pair.group_a, pair.group_b, 1));
                                    }
                                }
                            }/>
                    </div>
                    <div class="map-bubbles is-ring" aria-label="댓글 의견 묶음">
                        // Dashed lines between genuinely intersecting bundles.
                        {move || common.get().then(|| view! {
                            <svg class="map-cross-lines" viewBox=format!("0 0 {CANVAS_W} {CANVAS_H}") aria-hidden="true">
                                {line_intersections.iter().filter_map(|pair| {
                                    let a = line_positions.iter().find(|item| item.0 == pair.group_a)?;
                                    let b = line_positions.iter().find(|item| item.0 == pair.group_b)?;
                                    let active = pair_a.get().as_deref() == Some(pair.group_a.as_str()) && pair_b.get().as_deref() == Some(pair.group_b.as_str());
                                    let faint = pair_a.get().is_some() && !active;
                                    Some(view! {
                                        <line x1=a.1 + a.3 / 2.0 y1=a.2 + a.3 / 2.0 x2=b.1 + b.3 / 2.0 y2=b.2 + b.3 / 2.0
                                            class=if faint { "faint" } else { "" }/>
                                    })
                                }).collect_view()}
                            </svg>
                        })}
                        {{
                            data_groups.into_iter().enumerate().map(|(index, group)| {
                                let selected = selected_group.get() == Some(group.id.clone());
                                let pair_selected = pair_a.get().as_deref() == Some(group.name.as_str()) || pair_b.get().as_deref() == Some(group.name.as_str());
                                let in_cross = data_intersections.iter().any(|pair| pair.group_a == group.name || pair.group_b == group.name);
                                let state = if pair_selected || selected { MapBubbleState::Selected }
                                    else if common.get() && (pair_a.get().is_some() || pair_b.get().is_some() || !in_cross) { MapBubbleState::Dim }
                                    else { MapBubbleState::Default };
                                let (_, x, y, d) = positions.get(index).cloned().unwrap_or((String::new(), 0.0, 0.0, 96.0));
                                let center = Some((x, y));
                                let ring = (x, y, d);
                                let clicked = group.clone();
                                view! { <>
                                    <MapBubble props=MapBubbleData { label:group.name.clone(), value:Some(format!("{}%", group.percent)), diameter:d as u16, state, center }
                                        on_select=Callback::new(move |()| on_bubble.run(clicked.clone()))/>
                                    {group.mine.then(|| view! {
                                        <img class="map-my-ring" src="public/brand/demo/my-ring.png" alt="" style=format!("left:{:.1}px;top:{:.1}px;width:{:.1}px;height:{:.1}px", ring.0 - 5.0, ring.1 - 5.0, ring.2 + 10.0, ring.2 + 10.0)/>
                                        <span class="map-my-tag" style=format!("left:{:.1}px;top:{:.1}px", ring.0 + ring.2 / 2.0, ring.1 + ring.2)>"내 의견"</span>
                                    })}
                                </> }
                            }).collect_view()
                        }}
                        {move || {
                            let label = if issue_id.get() == Some(AI_CHEATING_ISSUE_ID) {
                                AI_CHEATING_CENTER_LABEL.to_owned()
                            } else {
                                issue_title.clone()
                            };
                            view! { <MapBubble props=MapBubbleData { label, value:None, diameter:120, state:MapBubbleState::Issue, center:Some(ISSUE_CENTER) }
                                on_select=Callback::new(|()| {})/> }
                        }}
                    </div>
                    <crate::components::coach::Coach key="mapBubble" text="버블을 눌러 이유를 살펴보세요" class="coach-map".to_owned() pointer="up".to_owned()/>
                    <p class="map-caption">"버블 크기는 댓글 비중이에요. 눌러서 왜 그렇게 생각하는지 살펴보세요."</p>
                    // DEC-261202-common-ground: shared points across groups, always with their evidence.
                    <section class="map-common-ground" aria-labelledby="map-common-ground-title">
                        <h3 id="map-common-ground-title">"여러 묶음이 함께 동의하는 점"</h3>
                        {if common_ground.is_empty() {
                            view! { <p class="map-common-ground-empty">"아직 묶음을 넘어 함께 동의하는 점을 찾지 못했어요."</p> }.into_any()
                        } else {
                            view! { <ul>{common_ground.into_iter().map(|item| view! {
                                <li><p class="map-common-ground-point">{item.point}</p>
                                    <p class="map-common-ground-evidence">{format!("근거 댓글 {}개 · 묶음 {}개", item.comment_count, item.group_count)}</p></li>
                            }).collect_view()}</ul> }.into_any()
                        }}
                    </section>
                    {move || if common.get() && pair_a.get().is_some() && pair_b.get().is_some() {
                        // Figma 8010:5497: the 교차점 result is a bottom sheet over the map (handle, title, ✕).
                        view! { <section class="map-intersection-sheet" role="dialog" aria-label="공통 교차점">
                            <div class="prism-sheet-handle" aria-hidden="true"></div>
                            <header class="map-intersection-head">
                                <p class="map-intersection-title">{format!("{} × {}", pair_a.get().unwrap_or_default(), pair_b.get().unwrap_or_default())}</p>
                                <button type="button" class="map-intersection-close" aria-label="공통 교차점 닫기"
                                    on:click=move |_| { pair_a.set(None); pair_b.set(None); intersection.set(None); }>"✕"</button>
                            </header>
                            // The 6-4 switch repeats here so the reader can leave compare mode from the result sheet.
                            <div class="map-common-toggle-row"><span>"공통 교차점 보기"</span>
                                <button type="button" role="switch" aria-checked=move || common.get().to_string() class="map-switch"
                                    on:click=move |_| toggle_common.run(())>{move || if common.get() { "켜짐" } else { "꺼짐" }}</button></div>
                            // Figma 8010:5443: the pair-state heading and helper line (absent in the empty state 8010:5497).
                            {move || intersection.get().filter(|item| !item.none).map(|_| view! { <h2>"두 묶음을 비교했어요"</h2> })}
                            {intersection.get().map(|item| view! { <>
                                {if item.none { view! { <p class="map-none-title">"공통점을 아직 찾지 못했어요"</p><p>"이 두 묶음 사이에서는 겹치는 이유가 보이지 않아요. 다른 묶음을 눌러 보세요."</p> }.into_any() }
                                 else { view! { <><h3>"함께 중요하게 보는 점"</h3>{item.common_points.into_iter().map(|point| view! { <p>{point}</p> }).collect_view()}
                                    <div class="map-pager"><button type="button" disabled={item.page <= 1} on:click={let (a, b, page) = (item.group_a.clone(), item.group_b.clone(), item.page); move |_| update_intersection(a.clone(), b.clone(), page.saturating_sub(1))}>"‹"</button>
                                    <span>{format!("{}/{}", item.page, item.pages)}</span><button type="button" disabled={item.page >= item.pages} on:click=move |_| update_intersection(item.group_a.clone(), item.group_b.clone(), item.page + 1)>"›"</button></div>
                                    <h3>"의견이 갈리는 지점"</h3><p>{item.divergence}</p></> }.into_any()}}
                            </> })}
                            {move || intersection.get().filter(|item| !item.none).map(|_| view! { <p>"다른 버블을 누르면 비교할 묶음이 바뀌어요"</p> })}
                        </section> }.into_any()
                    } else { view! { <span></span> }.into_any() }}
                    <p class="map-footer">{format!("댓글 {count}개 기준 · 전체 여론이 아니에요")}</p>
                    <div class="bottom-cta"><button type="button" class="prism-button prism-button--primary"
                        on:click=move |_| on_navigate.run(Screen::Home)>"다른 이슈 보러 가기"</button></div>
                </> }.into_any()
            }
        }}
        {move || if let Some(group_id) = selected_group.get() {
            groups().into_iter().find(|group| group.id == group_id).map(|group| {
                view! { <crate::screens::opinion_map_detail::GroupDetailSheet group=group
                    article=selected_article token=token common=common on_common_toggle=toggle_common
                    on_correct=Callback::new(move |()| { requested_group.set(String::new()); correction_open.set(true); })
                    on_close=Callback::new(move |()| selected_group.set(None))/> }.into_any()
            }).unwrap_or_else(|| view! { <span></span> }.into_any())
        } else { view! { <span></span> }.into_any() }}
        {move || if correction_open.get() {
            groups().into_iter().find(|group| Some(group.id.clone()) == selected_group.get())
                .map(|group| correction_sheet(CorrectionContext { group, groups:groups(), requested:requested_group, token,
                    open:correction_open, done:correction_done, error:correction_error, pending:correction_pending }))
                .unwrap_or_else(|| view! { <span></span> }.into_any())
        } else { view! { <span></span> }.into_any() }}
        {move || if help_open.get() { response().map(|data| view! { <crate::screens::opinion_map_detail::HowToReadSheet response=data on_close=Callback::new(move |()| help_open.set(false))/> }.into_any()).unwrap_or_else(|| view! { <span></span> }.into_any()) } else { view! { <span></span> }.into_any() }}
        <crate::components::toast::Toast open=correction_done message="분류 수정 요청을 보냈어요".to_owned()/>
    </section> }.into_any()
}

#[cfg(test)]
mod ring_tests {
  use super::{bubble_diameter, ring_center, ring_diameter, share_ranks, slot_center, CANVAS_H, CANVAS_W, RING_RADIUS};

  #[test]
  fn first_slot_sits_at_the_top_centre() {
    let (x, y) = ring_center(0, 5);
    assert!((x - CANVAS_W / 2.0).abs() < 0.01, "x={x}");
    assert!(y < CANVAS_H / 2.0);
  }

  #[test]
  fn every_slot_stays_inside_the_canvas_with_the_largest_bubble() {
    // Worst case: six bundles at the 118px cap.
    let radius = f32::from(ring_diameter(100)) / 2.0;
    assert!(radius <= 57.0);
    for count in 3..=6 {
      for index in 0..count {
        let (x, y) = ring_center(index, count);
        assert!(x - radius >= 0.0, "left clip at {count}/{index}: {x}");
        assert!(x + radius <= CANVAS_W, "right clip at {count}/{index}: {x}");
        assert!(y - radius >= 0.0, "top clip at {count}/{index}: {y}");
        assert!(y + radius <= CANVAS_H, "bottom clip at {count}/{index}: {y}");
      }
    }
  }

  #[test]
  fn adjacent_slots_do_not_overlap_at_six_bundles() {
    let count = 6;
    let radius = f32::from(ring_diameter(100)) / 2.0;
    let chord = 2.0 * RING_RADIUS * (std::f32::consts::PI / count as f32).sin();
    assert!(chord >= radius * 2.0, "chord {chord} < diameter {}", radius * 2.0);
  }

  #[test]
  fn diameter_is_share_proportional_and_capped() {
    // Figma 8010:5497 measured sizes.
    assert_eq!(bubble_diameter(8), 72);
    assert_eq!(bubble_diameter(0), 72);
    assert_eq!(bubble_diameter(13), 92);
    assert_eq!(bubble_diameter(21), 112);
    assert_eq!(bubble_diameter(25), 126);
    assert_eq!(bubble_diameter(33), 150);
    assert_eq!(bubble_diameter(50), 150);
    assert_eq!(ring_diameter(50), 114);
  }

  #[test]
  fn largest_share_takes_the_frame_slot_zero_and_ties_keep_order() {
    assert_eq!(share_ranks(&[8, 33, 21, 25, 13]), vec![4, 0, 2, 1, 3]);
    assert_eq!(share_ranks(&[20, 20]), vec![0, 1]);
    assert_eq!(slot_center(0), (85.0, 90.0));
  }
}
