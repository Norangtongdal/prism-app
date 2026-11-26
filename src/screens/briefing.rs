//! 브리핑 tab (DEC-261124-briefing-redesign-4a1c): issue question, 30초 상황 정리,
//! impact chips, related sources, and the sources sheet. API summary text stays plain text; private article bodies are never
//! rendered (DEC-005).
use {
  super::{
    briefing_data::{attributed_impacts, debug_content, from_article},
    states::{ConfirmDialog, DialogTone},
    summaries::safe_source,
  },
  crate::{
    api,
    types::{Article, Items, Screen},
  },
  leptos::{
    prelude::{IsDisposed, *},
    task::spawn_local,
  },
};


// IA10 related articles for issues whose briefing has not been generated yet.
async fn fill_related(content: RwSignal<super::briefing_data::BriefingContent>, article_id: i64, generation: RwSignal<u64>, run: u64) {
  content.update(|value| value.related_loading = true);
  let path = format!("/v1/articles/{article_id}/perspectives");
  let result = api::request::<Items<Article>>("GET", &path, None, None::<&()>).await;
  if content.is_disposed() || generation.get_untracked() != run {
    return;
  }
  content.update(|value| value.related_loading = false);
  match result {
    Ok(items) => content.update(|c| {
      c.related = items.items.into_iter().filter(|article| !c.sources.iter().any(|member| member.id == article.id)).collect();
      c.related_error = None;
    }),
    Err(message) => content.update(|c| c.related_error = Some(message)),
  }
}

#[component]
pub fn Briefing(
  screen: RwSignal<Screen>,
  token: RwSignal<Option<String>>,
  selected: RwSignal<Option<Article>>,
  selected_issue: RwSignal<Option<i64>>,
  thought_buffer_open: RwSignal<bool>,
  /// The session-scoped saved-issue set shared with Home, Explore and Saved.
  saved: RwSignal<super::home::SavedState>,
  /// Set by a home card's source count (MVP tier 2, 4-6): consumed on mount.
  #[prop(optional)] sources_intent: Option<RwSignal<bool>>,
) -> impl IntoView {
  #[cfg(debug_assertions)]
  if crate::debug::frame_from_query()
    .and_then(crate::debug::DebugFrame::comments_fixture)
    .is_some()
  {
    return view! { <super::comments::Comments screen=screen/> }.into_any();
  }
  let login_prompt = RwSignal::new(false);
  let save = RwSignal::new(false);
  let save_pending = RwSignal::new(false);
  let save_error = RwSignal::new(String::new());
  let sources_sheet = RwSignal::new(false);
  // MVP 4-6 업데이트 이력: loaded with the issue, shown in the sources sheet.
  let update_history = RwSignal::new(Vec::<crate::types::IssueUpdate>::new());
  // 4-6 변경 내용 (8010:5292): one line beside the update rows, from the API `change_note`.
  let change_note = RwSignal::new(None::<String>);
  // Debug fixture (Figma 8010:5292): the sources sheet shows its 업데이트 rows.
  #[cfg(debug_assertions)]
  if crate::debug::frame_from_query().and_then(crate::debug::DebugFrame::briefing_fixture)
    == Some(crate::debug::BriefingFixture::SourcesSheet)
  {
    let now = (js_sys::Date::now() / 1000.0) as i64;
    update_history.set(vec![
      crate::types::IssueUpdate { at: now - 1_800, source_count: 1 },
      crate::types::IssueUpdate { at: now - 21_600, source_count: 2 },
    ]);
    change_note.set(Some("시민 의견 수렴 일정 내용을 추가했어요".to_owned()));
  }
  if let Some(intent) = sources_intent {
    if intent.get_untracked() {
      sources_sheet.set(true);
      intent.set(false);
    }
  }
  let source_target = RwSignal::new(None::<i64>);
  let retry = RwSignal::new(0_u32);

  Effect::new(move |_| {
    if sources_sheet.get() {
      if let Some(id) = source_target.get() {
        let element_id = format!("briefing-source-{id}");
        if let Some(element) = web_sys::window()
          .and_then(|window| window.document())
          .and_then(|document| document.get_element_by_id(&element_id))
        {
          element.scroll_into_view();
        }
      }
    }
  });

  // Seed content from debug fixture or selected article.
  let initial_content = debug_content().unwrap_or_else(|| {
    selected
      .get_untracked()
      .as_ref()
      .map(from_article)
      .unwrap_or_default()
  });
  let content = RwSignal::new(initial_content.clone());
  if initial_content.sources_sheet_open {
    sources_sheet.set(true);
  }

  // Load the current issue snapshot and retry on the related-content error
  // action.
  #[cfg(debug_assertions)]
  let is_debug = crate::debug::frame_from_query()
    .is_some_and(|frame| frame.briefing_fixture().is_some() || frame.thought_buffer_fixture().is_some());
  #[cfg(not(debug_assertions))]
  let is_debug = false;

  // The opener decides which issue this screen shows: a real issue id goes
  // to the per-issue detail fetch, article-only entries fall back to the
  // list scan. The id is read once per mount so a retry re-uses the same
  // issue and a stale id from a previous issue is never applied.
  let detail_id = selected_issue.get_untracked();

  // Spec 4-1: the briefing reads the issue feed shared by the three tabs.
  let shared_feed = super::issue_share::SharedIssueFeed::from_context();
  let request_generation = RwSignal::new(0_u64);
  Effect::new(move |_| {
    let _ = retry.get();
    if is_debug {
      #[cfg(debug_assertions)]
      if crate::debug::frame_from_query().and_then(crate::debug::DebugFrame::briefing_fixture)
        == Some(crate::debug::BriefingFixture::RelatedError)
        && retry.get_untracked() > 0
      {
        content.update(|value| {
          value.related_error = None;
          value.related = vec![Article {
            id:            902,
            url:           "https://example.com/debug-related".into(),
            title:         "도심 통행 제한 정책 사례".into(),
            provider:      "샘플 매체".into(),
            category:      "사회".into(),
            published_at:  "2026-10-28".into(),
            summary:       Some("다른 도시의 정책 사례를 다룹니다.".into()),
            ai_generated:  false,
            summary_model: None,
          }];
        });
      }
      return;
    }
    // Article-only entries scan the list; issue-id entries fetch by id
    // even without a seed article (thought records carry only the id).
    let article = selected.get();
    if article.is_none() && detail_id.is_none() {
      content.update(|value| { value.loading = false; value.unavailable = true; });
      return;
    }
    request_generation.update(|value| *value = value.wrapping_add(1));
    let run = request_generation.get_untracked();
    content.update(|value| {
      value.loading = true;
      value.related_error = None;
      value.load_error = None;
      value.related_loading = false;
      value.unavailable = false;
    });
    spawn_local(async move {
      // A known issue id takes the direct detail fetch; article-only
      // entries keep the existing list-scan fallback.
      let fetched = match detail_id {
        Some(issue_id) => api::fetch_issue_detailed(issue_id, None)
          .await
          .map(|issue| vec![issue])
          .map_err(|failure| (failure.status, failure.message)),
        None => match article.as_ref().map(|item| item.id) {
          Some(article_id) => super::issue_share::issues_for_article(shared_feed, article_id, None).await
            .map_err(|message| (0, message)),
          None => Ok(Vec::new()),
        },
      };
      match fetched {
        Ok(issues) => {
          // The screen may have unmounted while the request was in
          // flight; reading a disposed signal panics.
          if content.is_disposed() {
            return;
          }
          if request_generation.get_untracked() != run {
            return;
          }
          let matched = match detail_id {
            Some(issue_id) => issues.into_iter().find(|issue| issue.id == issue_id),
            None => {
              let Some(article) = article.as_ref() else {
                return;
              };
              issues
                .into_iter()
                .find(|issue| issue.articles.iter().any(|item| item.id == article.id))
            },
          };
          if let Some(issue) = matched {
            // The related fallback anchors on the opener's
            // article for list-scan entries; id-carrying entries
            // anchor on the issue's own first article so a stale
            // opener article can never pull foreign related articles.
            let anchor = if detail_id.is_some() {
              issue.articles.first().map(|item| item.id)
            } else {
              article.as_ref().map(|item| item.id)
            };
            let had_briefing = issue.briefing.is_some();
            update_history.set(issue.updates.clone());
            change_note.set(issue.change_note.clone());
            content.update(|value| {
             value.loading = false;
             value.unavailable = false;
              value.briefing_missing = issue.briefing.is_none();
              value.issue_id = Some(issue.id);
              value.category = issue.category;
              value.title = issue.title;
              value.source_count = issue.articles.len();
              value.updated_at_epoch = issue.updated_at;
              value.updated_at = crate::components::issue_header::issue_update_label(issue.updated_at);
              value.sources = issue.articles.clone();
              value.comment_count = Some(issue.comment_count);
              if let Some(briefing) = issue.briefing {
                // Older cached briefings return the screen fields as null; each block then hides itself.
                value.question = briefing.question;
                value.input_source_ids = briefing.input_source_ids;
                value.facts = briefing.facts.unwrap_or_default();
                value.impacts = attributed_impacts(
                  briefing.impacts.as_deref().unwrap_or(&[]), briefing.impact_evidence.as_deref().unwrap_or(&[]), &value.sources,
                );
                value.attributed_title = briefing.applies_to_source_ref.and_then(|id| value.sources.iter()
                  .find(|s| s.id == id && Some(&s.title) == briefing.applies_to.as_ref())
                  .map(|s| format!("{} 보도 제목: {}", s.provider, s.title)));
                value.applies_to = (briefing.applies_to.is_some() || !value.impacts.is_empty()
                  || briefing.impacts.is_some_and(|rows| !rows.is_empty()))
                  .then(|| "개인에게 미칠 구체적인 영향은 아직 확인되지 않았어요.".into());
                value.body = briefing.body;
                if value.facts.is_empty() && value.body.is_empty() {
                  value.body.extend(briefing.perspectives.iter().filter_map(|p| value.sources.iter()
                    .find(|source| source.id == p.source_ref).map(|source| format!("{} · {}: {}", source.provider, p.name, p.claim))));
                }
                value.related = briefing.related;
              } else {
                value.question = None;
                value.input_source_ids = None;
                value.facts.clear();
                value.impacts.clear();
                value.attributed_title = None;
                value.applies_to = None;
                value.body.clear();
                value.related.clear();
              }
            });
            // The saved set is loaded once per session at the shell
            // level and shared, so this screen reads it directly.
             if !had_briefing {
              if let Some(anchor_id) = anchor {
                fill_related(content, anchor_id, request_generation, run).await;
              }
            }
          } else {
            content.update(|value| {
              value.loading = false;
              value.unavailable = true;
            });
          }
        },
        Err((status, message)) if !content.is_disposed() && request_generation.get_untracked() == run => content.update(|value| {
          value.loading = false;
          if detail_id.is_some() && status == 404 {
            value.unavailable = true;
          } else {
            value.load_error = Some(message);
          }
        }),
        Err(_) => {},
      }
    });
  });

  // The MVP has no account gate: every destination is reachable without a
  // login, so navigation passes straight through.
  let gate = move |target: Screen| screen.set(target);

  let is_saved = move || {
    if is_debug {
      return save.get();
    }
    content
      .get()
      .issue_id
      .is_some_and(|issue_id| saved.with(|state| state.is_saved(issue_id)))
  };
  let save_busy = move || {
    if is_debug {
      return save_pending.get();
    }
    content
      .get()
      .issue_id
      .is_some_and(|issue_id| saved.with(|state| state.is_pending(issue_id)))
  };
  let toggle_saved_issue = move || {
    if is_debug {
      save.update(|value| *value = !*value);
      return;
    }
    if token.get_untracked().is_none() {
      save_error.set("지금은 저장할 수 없어요. 잠시 뒤 다시 시도해 주세요.".into());
      return;
    }
    let Some(issue_id) = content.get_untracked().issue_id else {
      save_error.set("이슈 저장 정보를 불러오지 못했어요. 다시 시도해 주세요.".into());
      return;
    };
    save_error.set(String::new());
    let save_now = !saved.with(|state| state.is_saved(issue_id));
    super::home::spawn_issue_save(
      saved,
      token,
      screen,
      issue_id,
      save_now,
      Callback::new(move |message| save_error.set(message)),
    );
  };

  view! { <section class="page briefing">
        // Top bar
        // Figma TopBar/Detail (10:228) on IA08: `Show trailing: false` — the MVP
        // briefing top bar carries only the back affordance.
        <header class="detail-topbar briefing-bar">
            <button type="button" class="detail-topbar-button" aria-label="목록으로" on:click=move |_| screen.set(Screen::Home)>
                <img src="public/brand/icons/arrow-left.svg" alt=""/>
            </button>
            <p class="briefing-bar-title">"이슈 브리핑"</p>
            // HIDDEN (MVP C/D2): 이슈 저장 토글. 저장 상태·요청 배선
            // (is_saved/save_busy/toggle_saved_issue)은 사후 삭제 패스까지 보존한다.
            <button type="button" class="detail-topbar-button save-toggle" hidden=true aria-pressed=move || is_saved().to_string()
                aria-label=move || if save_busy() { "처리 중" } else if is_saved() { "저장 취소" } else { "저장하기" }
                disabled=save_busy
                on:click=move |_| toggle_saved_issue()>
                <img src=move || if is_saved() { "public/brand/icons/bookmark-filled.svg" } else { "public/brand/icons/bookmark.svg" } alt=""/>
            </button>
        </header>
        {move || if save_error.get().is_empty() { view! { <span></span> }.into_any() } else { view! { <p class="form-error" role="alert">{save_error.get()}</p> }.into_any() }}

        <Show when=move || content.get().unavailable>
            <div class="briefing-unavailable" role="status">
                <img src="public/brand/character-pout.png" alt=""/>
                <h1>"이 이슈를 볼 수 없어요"</h1>
                <p>"삭제되었거나 더 이상 제공되지 않는 이슈예요"</p>
                <button type="button" class="prism-button" on:click=move |_| screen.set(Screen::Home)>"목록으로 돌아가기"</button>
            </div>
        </Show>
        <Show when=move || content.get().load_error.is_some() && !content.get().unavailable>
            <div class="briefing-unavailable" role="alert">
                <h1>"브리핑을 불러오지 못했어요"</h1>
                <p>{move || content.get().load_error.unwrap_or_default()}</p>
                <button type="button" class="prism-button" on:click=move |_| retry.update(|value| *value = value.wrapping_add(1))>"다시 시도"</button>
                <button type="button" class="prism-button" on:click=move |_| screen.set(Screen::Home)>"목록으로"</button>
            </div>
        </Show>

        // Figma mockup order: header, tabs, then the sections and CTA. Tabs stay
        // visible while the skeleton loads, as they did before the redesign.
        <Show when=move || !content.get().unavailable && content.get().load_error.is_none() && !content.get().loading>
            {move || {
                let c = content.get();
                view! {
                    <header class="briefing-header">
                        <span class="briefing-category">{c.category.clone()}</span>
                        <h1 class="briefing-title">{c.title.clone()}</h1>
                        <button type="button" class="briefing-sources-link" on:click=move |_| sources_sheet.set(true)>
                            {format!("출처 {}", c.source_count)}
                            <span aria-hidden="true">"›"</span>
                        </button>
                    </header>
                }
            }}
        </Show>

        <Show when=move || !content.get().unavailable && content.get().load_error.is_none()>
            <crate::screens::issue_tabs::IssueTabs active=Screen::Briefing on_navigate=Callback::new(gate) save=None
                comment_count=Signal::derive(move || content.get().comment_count)/>
        </Show>

        <Show when=move || content.get().loading && !content.get().unavailable>
            <div class="briefing-loading">
                <p role="status">"브리핑을 불러오는 중이에요."</p>
                <div class="briefing-skeleton" aria-hidden="true">
                    <span class="bs-chip"></span>
                    <span class="bs-title"></span>
                    <span class="bs-meta"></span>
                    <span class="bs-block"></span>
                    <span class="bs-block bs-block-short"></span>
                    <span class="bs-line"></span>
                    <span class="bs-line"></span>
                    <span class="bs-line bs-line-short"></span>
                </div>
            </div>
        </Show>

        <Show when=move || !content.get().unavailable && content.get().load_error.is_none() && !content.get().loading>
            {move || {
                let c = content.get();
                if c.briefing_missing {
                    return view! { <>
                        <section class="briefing-unavailable" role="status">
                            <h2>"아직 브리핑을 준비하고 있어요"</h2>
                            <p>"브리핑은 이슈가 준비된 뒤 제공돼요. 댓글은 지금 확인할 수 있어요."</p>
                        </section>
                        <super::briefing_sections::BriefingSections content=c
                            retry=Callback::new(move |()| retry.update(|value| *value = value.wrapping_add(1)))/>
                    </> }.into_any();
                }
                view! { <>
                    <super::briefing_sections::BriefingSections
                        content=c
                        retry=Callback::new(move |()| retry.update(|value| *value = value.wrapping_add(1)))
                    />

                    // Bottom CTA: fixed bar; the page reserves its height so nothing hides.
                    <div class="briefing-cta-bar">
                        <p class="briefing-cta-caption">"이 이슈, 나는 어떻게 생각하나요?"</p>
                        <button class="primary cta" on:click=move |_| thought_buffer_open.set(true)>
                            <img src="public/brand/icons/lightbulb.svg" alt=""/>"내 생각 정리하기"
                        </button>
                    </div>
                </> }.into_any()
            }}
        </Show>

        // Sources sheet — the home_sheet dialog contract (home_sheet.rs:154-188):
        // focus moves to the close button with the body scroll locked, and on
        // close the opener is refocused and the prior overflow restored.
        // The sources sheet uses the shared SheetShell, so it gets the same
        // chrome, focus trap, active-sheet ownership and focus recovery as every
        // other sheet.
        {move || if sources_sheet.get() {
            let c = content.get();
            view! {
                <super::sheets::SheetShell open=Signal::derive(move || sources_sheet.get())
                    on_close=Callback::new(move |()| { sources_sheet.set(false); source_target.set(None); })
                    title="출처 · 업데이트" overlay_class="briefing-sheet-overlay" section_class="briefing-sheet">
                    <div class="sources-sheet-body">
                        <p class="sources-sheet-issue">{c.title.clone()}</p>
                        <p>{format!("출처 {}", c.source_count)}</p>
                        <p>{if c.input_source_ids.is_some() { "이슈 구성 기사 중 브리핑 생성에 사용한 기사에는 ‘요약 출처’를 표시했어요." } else { "이 이슈의 구성 기사예요. 브리핑에 쓰인 정확한 기사 목록은 제공되지 않았어요." }}</p>
                        <p>{format!("이슈 목록 갱신 {}", c.updated_at)}</p>
                        <p class="sources-time-note">"시각은 기기 시간대 기준이에요. 아래에는 기사 발행 시각과 수집 시간대를 따로 표시해요. 브리핑 생성 시각은 제공되지 않아요."</p>
                        <ul class="briefing-source-list">{c.sources.into_iter().map(|source| {
                            let target_id = format!("briefing-source-{}", source.id);
                            let href = safe_source(&source.url);
                            let used = c.input_source_ids.as_ref().is_some_and(|ids| ids.contains(&source.id));
                            let published = crate::components::issue_header::source_time_label(&source.published_at);
                            let published = if published.is_empty() { "발행 시각 정보 없음".to_owned() } else { format!("발행 {published}") };
                            view! { <li id=target_id>
                                <strong>{source.provider}</strong><span>{source.title}</span>
                                {used.then(|| view! { <span>"요약 출처"</span> })}
                                <time class="briefing-source-time">{published}</time>
                                {href.map(|url| view! { <a href=url target="_blank" rel="noopener noreferrer" aria-label="기사 보기"><img src="public/brand/icons/external-link.svg" alt=""/></a> })}
                            </li> }
                        }).collect_view()}</ul>
                        <h3 class="briefing-update-title">"기사 수집 기록"</h3>
                        {move || change_note.get().map(|note| view! {
                            <div class="briefing-change-note"><span>"변경 내용"</span><p>{note}</p></div>
                        })}
                        {move || {
                            let rows = update_history.get();
                            if rows.is_empty() {
                                view! { <p class="briefing-update-empty">"아직 업데이트 기록이 없어요"</p> }.into_any()
                            } else {
                                view! { <ul class="briefing-update-list">{rows.into_iter().map(|row| view! {
                                    <li><span>{format!("출처 {}개 추가", row.source_count)}</span>
                                        <time>{crate::components::issue_header::issue_update_label(row.at)}</time></li>
                                }).collect_view()}</ul> }.into_any()
                            }
                        }}
                    </div>
                </super::sheets::SheetShell>
            }.into_any()
        } else { view! { <span></span> }.into_any() }}

        <ConfirmDialog open=login_prompt id="briefing-login" tone=DialogTone::Confirm
            title="로그인이 필요해요"
            message="저장, 댓글, 생각 기록은 로그인 후 이용할 수 있어요."
            confirm_label="로그인하기" cancel_label="취소"
            on_confirm=move |()| { login_prompt.set(false); screen.set(Screen::Login); }
            on_cancel=move |()| login_prompt.set(false)/>
    </section> }.into_any()
}

#[cfg(test)]
mod tests {
  use super::safe_source;

  #[test]
  fn only_clean_https_links_pass() {
    assert!(safe_source("https://news.example.com/a?b=1").is_some());
    assert!(safe_source("http://news.example.com").is_none());
    assert!(safe_source("javascript:alert(1)").is_none());
  }
}
