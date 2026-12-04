use leptos::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use web_sys::{Element, HtmlElement, ScrollIntoViewOptions, ScrollLogicalPosition};

#[derive(Clone, Copy, PartialEq, Eq)]
enum BuilderBadge {
    Shopify,
    WordPressElementor,
    WordPressOxygen,
    WordPressWPBakery,
    WordPressOnly,
}

struct ProjectItem {
    id: &'static str,
    title: &'static str,
    image: &'static str,
    description_html: &'static str,
    status: &'static str,
    timeline: &'static str,
    badge: BuilderBadge,
    primary_url: &'static str,
    primary_label: &'static str,
    secondary_url: Option<&'static str>,
    secondary_label: Option<&'static str>,
}

fn projects_data() -> Vec<ProjectItem> {
    vec![
        ProjectItem {
            id: "proj-1",
            title: "Pablo & Truff",
            image: "image/pabloandtruff1.png",
            description_html: "Pablo &amp; Truff is a Shopify-based Australian online store offering premium dog and cat accessories, designed for style, comfort, and everyday use. The website was developed over approximately one month and delivers a clean, modern shopping experience for pet lovers.",
            status: "Finished (Website Manager)",
            timeline: "Approx. a month",
            badge: BuilderBadge::Shopify,
            primary_url: "https://pabloandtruff.com.au/",
            primary_label: "Visit site",
            secondary_url: None,
            secondary_label: None,
        },
        ProjectItem {
            id: "proj-2",
            title: "Grey Street Surgery",
            image: "image/greystreet.png",
            description_html: "Grey Street Surgery is a long-established general medical practice in Northam, Western Australia, providing comprehensive healthcare services for individuals and families. The website was built using WordPress and Elementor and completed in less than two weeks, focusing on clarity, accessibility, and patient-friendly design.",
            status: "Finished (Website Manager)",
            timeline: "Approx. 2 weeks",
            badge: BuilderBadge::WordPressElementor,
            primary_url: "https://greystsurgery.com.au/",
            primary_label: "Visit site",
            secondary_url: None,
            secondary_label: None,
        },
        ProjectItem {
            id: "proj-3",
            title: "Hammond Park GP Cliic",
            image: "image/hammondpark.png",
            description_html: "Hammond Park Family Practice is a modern medical practice website providing clear information on services, doctors, and patient resources for the local community. The website was created in less than one week using WordPress and Elementor, with a focus on clarity, usability, and responsive design.",
            status: "Finished (Website Manager)",
            timeline: "Approx. 1 week",
            badge: BuilderBadge::WordPressElementor,
            primary_url: "https://hammondparkfamilypractice.com.au/",
            primary_label: "Visit site",
            secondary_url: None,
            secondary_label: None,
        },
        ProjectItem {
            id: "proj-4",
            title: "EnviroBren",
            image: "image/envirobren.png",
            description_html: "EnviroBren is an Australian e-commerce website that I redesigned from the ground up using Elementor, creating a modern, responsive, and user-friendly platform that highlights vegan, eco-friendly, and reusable products with clear navigation and engaging presentation.",
            status: "Finished (Website Manager)",
            timeline: "Approx. 2 weeks",
            badge: BuilderBadge::WordPressElementor,
            primary_url: "https://envirobren.com.au/",
            primary_label: "Visit site",
            secondary_url: None,
            secondary_label: None,
        },
        ProjectItem {
            id: "proj-5",
            title: "Jupiter Health Beechboro",
            image: "image/jupiter-beechboro.jpg",
            description_html: "Jupiter Health Beechboro is a family-friendly medical practice in Western Australia, offering a wide range of healthcare services including general practice, skin cancer checks, cosmetic care, and telehealth. The website was designed entirely from scratch with Elementor and completed in about one week, featuring a clean layout, easy navigation, and seamless online booking.",
            status: "Finished (Website Manager)",
            timeline: "Approx. 1 week",
            badge: BuilderBadge::WordPressElementor,
            primary_url: "https://jupiterhealthbeechboro.com.au/",
            primary_label: "Visit site",
            secondary_url: None,
            secondary_label: None,
        },
        ProjectItem {
            id: "proj-6",
            title: "Jupiter Dental Clinic",
            image: "image/jupiter-dental-clinic.jpg",
            description_html: "Jupiter Dental Clinic’s provides information about their family-friendly dental services in Byford, Western Australia. They offer general, cosmetic, emergency, children’s, and implant dentistry with modern equipment and a focus on patient comfort. The website was fully designed and developed using Elementor.",
            status: "Finished (Website Manager)",
            timeline: "Approx. 2 weeks",
            badge: BuilderBadge::WordPressElementor,
            primary_url: "https://jupiterdentalclinic.com/",
            primary_label: "Visit site",
            secondary_url: None,
            secondary_label: None,
        },
        ProjectItem {
            id: "proj-7",
            title: "Sukhothai Traditional Thai Massage",
            image: "image/sukhothai.jpg",
            description_html: "<b>Website Description</b>: It is a booking website for Sukhothai Traditional Thai Massage services, providing comprehensive information about the available treatments. Customers can also conveniently book services through an online form. The website was fully designed and developed using Elementor.",
            status: "Finished",
            timeline: "Approx. a week",
            badge: BuilderBadge::WordPressElementor,
            primary_url: "https://sukhothaimassage.com.au/",
            primary_label: "Visit site",
            secondary_url: None,
            secondary_label: None,
        },
        ProjectItem {
            id: "proj-8",
            title: "Custom Candle Co",
            image: "image/customcandleco.png",
            description_html: "<b>Website Description</b>: Custom Candle Co. transforms used liquor bottles into elegant, scented candles. Created on Shopify, my tasks include adding products and updating content as needed.",
            status: "Done",
            timeline: "Less than an hour per task",
            badge: BuilderBadge::Shopify,
            primary_url: "https://customcandleco.com/",
            primary_label: "Visit site",
            secondary_url: None,
            secondary_label: None,
        },
        ProjectItem {
            id: "proj-9",
            title: "Aplikasi Inovasi Bangsa",
            image: "image/aplikasiinovasbangsa.png",
            description_html: "<b>Website Description</b>: Specializing in creating cutting-edge software solutions that drive innovation and efficiency. Built on Oxygen Builder, it took me only a day to complete.",
            status: "Done",
            timeline: "A day",
            badge: BuilderBadge::WordPressOxygen,
            primary_url: "https://aplikasiinovasibangsa.com/",
            primary_label: "Visit site",
            secondary_url: None,
            secondary_label: None,
        },
        ProjectItem {
            id: "proj-10",
            title: "BPRKu.id",
            image: "image/bprku.jpg",
            description_html: "<b>Website Description</b>: A business profile website for BPR Digital and Online Banking System, built from start to finish on Oxygen Builder.",
            status: "Done",
            timeline: "Approx. 3 days",
            badge: BuilderBadge::WordPressOxygen,
            primary_url: "https://bprku.id/",
            primary_label: "Visit site",
            secondary_url: None,
            secondary_label: None,
        },
        ProjectItem {
            id: "proj-11",
            title: "Brooke Lovelace",
            image: "image/brookelovelace.png",
            description_html: "<b>Website Description</b>: Boutique residential design and development services website. I created the site from start to finish using a premium theme.",
            status: "Finished",
            timeline: "Approx. 2 weeks",
            badge: BuilderBadge::WordPressElementor,
            primary_url: "https://brookelovelace.com.au/",
            primary_label: "Visit site",
            secondary_url: None,
            secondary_label: None,
        },
        ProjectItem {
            id: "proj-12",
            title: "Ministry of HRCTD",
            image: "image/ministry.png",
            description_html: "<b>Website Description</b>: Official website for the Ministry of Human Resources, Culture, Tourism, and Development of the Republic of Palau. I created several pages and content, developed the blog template, and handled various other tasks.",
            status: "Finished, still managing",
            timeline: "Approx. 1-2 days per task",
            badge: BuilderBadge::WordPressElementor,
            primary_url: "https://ministryofhrctd.pw/",
            primary_label: "Visit site",
            secondary_url: None,
            secondary_label: None,
        },
        ProjectItem {
            id: "proj-13",
            title: "Outsource Developers",
            image: "image/outsource.png",
            description_html: "<b>Website Description</b>: A web development outsourcing company website. I built the site by implementing the provided design.",
            status: "Done",
            timeline: "TBA",
            badge: BuilderBadge::WordPressOxygen,
            primary_url: "https://outsource-developers.com/",
            primary_label: "Visit site",
            secondary_url: None,
            secondary_label: None,
        },
        ProjectItem {
            id: "proj-14",
            title: "Salty Folk",
            image: "image/saltyfolk.png",
            description_html: "<b>Website Description</b>: A website showcasing coastal experiences, community events, and educational initiatives in Perth, Australia. Built from start to finish using a provided design.",
            status: "Finished",
            timeline: "Less than a week",
            badge: BuilderBadge::WordPressElementor,
            primary_url: "https://saltyfolk.com.au/",
            primary_label: "Visit site",
            secondary_url: None,
            secondary_label: None,
        },
        ProjectItem {
            id: "proj-15",
            title: "Belau National Museum Palau",
            image: "image/belaunationalmuseum.png",
            description_html: "<b>Website Description</b>: A website for the Belau National Museum, featuring showcases, event scheduling, and visitor information. Built from start to finish on Oxygen Builder using a provided design.",
            status: "Done, currently offline",
            timeline: "Approx. a week",
            badge: BuilderBadge::WordPressOxygen,
            primary_url: "https://belaunationalmuseum.pw/",
            primary_label: "Visit site",
            secondary_url: None,
            secondary_label: None,
        },
        ProjectItem {
            id: "proj-16",
            title: "Dedicated IT",
            image: "image/dedicated-it.png",
            description_html: "<b>Website Description</b>: An outsourcing website specializing in web development, offering developers to oversee and manage client project requests. The design closely resembles Outsource Developers, with a few unique enhancements.",
            status: "Finished",
            timeline: "Less than a week",
            badge: BuilderBadge::WordPressOxygen,
            primary_url: "https://dedicated-it.com/",
            primary_label: "Visit site",
            secondary_url: None,
            secondary_label: None,
        },
        ProjectItem {
            id: "proj-17",
            title: "Palau Futures",
            image: "image/palaufutures.png",
            description_html: "<b>Website Description</b>: A website for all Palauans to access information on higher educational opportunities in the United States. It was originally built using Google Sites. The client wanted to transition to WordPress, so I recreated it with the existing design using Oxygen Builder.",
            status: "Finished",
            timeline: "Less than a week",
            badge: BuilderBadge::WordPressOxygen,
            primary_url: "https://palaufutures.com/",
            primary_label: "Visit site",
            secondary_url: None,
            secondary_label: None,
        },
        ProjectItem {
            id: "proj-18",
            title: "Pristine Paradise Palau",
            image: "image/pristine.png",
            description_html: "<b>Website Description</b>: Palau Visitors Authority Website, which contains a variety of information about Palau's tourist attractions, culture and more. I created many pages, blog templates, custom post type, archive pages, and many else. It also involves numerous custom javascript code.",
            status: "Finished, still managing",
            timeline: "Less than a day per task",
            badge: BuilderBadge::WordPressOxygen,
            primary_url: "https://pristineparadisepalau.com",
            primary_label: "Visit site",
            secondary_url: None,
            secondary_label: None,
        },
        ProjectItem {
            id: "proj-19",
            title: "Summerxsalt",
            image: "image/summerxsalt.png",
            description_html: "<b>Website Description</b>: An award-winning website for Perth’s beachside markets. I created numerous pages and content using WPBakery, incorporating JavaScript code for added functionality.",
            status: "Done",
            timeline: "Less than a month",
            badge: BuilderBadge::WordPressWPBakery,
            primary_url: "https://summerxsalt.com",
            primary_label: "Visit site",
            secondary_url: None,
            secondary_label: None,
        },
        ProjectItem {
            id: "proj-20",
            title: "Laser Skin Care",
            image: "image/laserskincare.png",
            description_html: "<b>Website Description</b>: A medical cosmetic and laser clinic website based in Perth, Australia. I created numerous pages and content based on the provided design.",
            status: "Finished",
            timeline: "Less than an hour per task",
            badge: BuilderBadge::WordPressElementor,
            primary_url: "https://laserskincare.com.au/",
            primary_label: "Visit site",
            secondary_url: None,
            secondary_label: None,
        },
        ProjectItem {
            id: "proj-21",
            title: "Ultimate Aesthetic",
            image: "image/ultimateaesthetic.png",
            description_html: "<b>Website Description</b>: A website for Perth’s leading cosmetic clinic, specializing in non-surgical cosmetic procedures, advanced dermal therapy, and skin and beauty treatments. Created using WPBakery, I added numerous pages and content.",
            status: "Finished",
            timeline: "Less that an hour per task",
            badge: BuilderBadge::WordPressWPBakery,
            primary_url: "https://ultimateaesthetics.com.au/",
            primary_label: "Visit site",
            secondary_url: None,
            secondary_label: None,
        },
        ProjectItem {
            id: "proj-22",
            title: "Mates That Matter",
            image: "image/matesthatmatter.png",
            description_html: "<b>Website Description</b>: A website for Sydney’s leading hidden disability social organization. The design has been updated, and I implemented the original design on the site, which can be viewed on Archive.org (click on Original Design).",
            status: "Done",
            timeline: "Less than two weeks",
            badge: BuilderBadge::WordPressElementor,
            primary_url: "https://www.matesthatmatter.com.au/",
            primary_label: "Visit site",
            secondary_url: Some("https://web.archive.org/web/20220614105545/https://www.matesthatmatter.com/"),
            secondary_label: Some("Original Design"),
        },
        ProjectItem {
            id: "proj-23",
            title: "DotX",
            image: "image/dotx.png",
            description_html: "<b>Website Description</b>: A website providing information about the Dotx mobile application, a Saving and Loan Union app. I created several pages and content using Oxygen Builder.",
            status: "Finished",
            timeline: "Less than two hours per task",
            badge: BuilderBadge::WordPressOxygen,
            primary_url: "https://www.dotx.id/",
            primary_label: "Visit site",
            secondary_url: None,
            secondary_label: None,
        },
        ProjectItem {
            id: "proj-24",
            title: "Kate Forsyth",
            image: "image/kateforsyth.png",
            description_html: "<b>Website Description</b>: A biography website for the famous Australian writer, Kate Forsyth. I created several pages and content using Oxygen Builder.",
            status: "Done",
            timeline: "Less than a week",
            badge: BuilderBadge::WordPressOxygen,
            primary_url: "https://kateforsyth.com.au/",
            primary_label: "Visit site",
            secondary_url: None,
            secondary_label: None,
        },
        ProjectItem {
            id: "proj-25",
            title: "KSP IKR",
            image: "image/kspikr.png",
            description_html: "<b>Website Description</b>: A website containing information about KSP IKR, a National Union Primary specializing in Savings and Loans. I added content and occasionally created new pages for the site.",
            status: "Done",
            timeline: "Less than a hour per task",
            badge: BuilderBadge::WordPressOxygen,
            primary_url: "https://kspikr.id/",
            primary_label: "Visit site",
            secondary_url: None,
            secondary_label: None,
        },
        ProjectItem {
            id: "proj-26",
            title: "Speedfest",
            image: "image/festivaloffest.png",
            description_html: "<b>Website Description</b>: An official website for the Festival of Speed event based in Perth, Australia. I created the page layout and added content to the site.",
            status: "Done",
            timeline: "Less than a week",
            badge: BuilderBadge::WordPressElementor,
            primary_url: "https://speedfest.au",
            primary_label: "Visit site",
            secondary_url: None,
            secondary_label: None,
        },
        ProjectItem {
            id: "proj-27",
            title: "Martin Box Marine",
            image: "image/martinboxmarine.png",
            description_html: "<b>Website Description</b>: A boat dealership website based in Western Australia. I implemented the designs on several pages, and the site is still in progress to go live.",
            status: "Done",
            timeline: "Less than a week",
            badge: BuilderBadge::WordPressElementor,
            primary_url: "https://www.martinboxmarine.com.au/",
            primary_label: "Visit site",
            secondary_url: None,
            secondary_label: None,
        },
        ProjectItem {
            id: "proj-28",
            title: "Midland Physio",
            image: "image/midlandphysio.png",
            description_html: "<b>Website Description</b>: A physiotherapy and allied health care services website based in Western Australia. I added content and created several pages for the site.",
            status: "Finished",
            timeline: "Less than a month",
            badge: BuilderBadge::WordPressElementor,
            primary_url: "https://www.midlandphysio.com.au/",
            primary_label: "Visit site",
            secondary_url: None,
            secondary_label: None,
        },
        ProjectItem {
            id: "proj-29",
            title: "Mount Lawley Physio and Pod",
            image: "image/mountlawley.png",
            description_html: "<b>Website Description</b>: A website specializing in Physiotherapy, Podiatry, and Massage services based in Western Australia. I created the site from start to finish by implementing the provided design.",
            status: "Finished",
            timeline: "Less than two weeks",
            badge: BuilderBadge::WordPressElementor,
            primary_url: "https://www.mountlawleyphysioandpod.com.au/",
            primary_label: "Visit site",
            secondary_url: None,
            secondary_label: None,
        },
        ProjectItem {
            id: "proj-30",
            title: "Mundaring Hills Physio",
            image: "image/mundaringphysio.png",
            description_html: "<b>Website Description</b>: A website providing information about physiotherapy services and the best clinical management in Mundaring, Western Australia. I created several pages and added content to the site.",
            status: "Finished",
            timeline: "Less than two weeks",
            badge: BuilderBadge::WordPressWPBakery,
            primary_url: "https://mundaringhillsphysio.com.au/",
            primary_label: "Visit site",
            secondary_url: None,
            secondary_label: None,
        },
        ProjectItem {
            id: "proj-31",
            title: "Munhing Restaurant",
            image: "image/munhing.png",
            description_html: "<b>Website Description</b>: A Chinese restaurant website where customers can place orders directly through the site. I created most of the pages and content, including the product menu.",
            status: "Done",
            timeline: "Less than two weeks (approx. an hour per tasks)",
            badge: BuilderBadge::WordPressWPBakery,
            primary_url: "https://munhingrestaurant.com.au/",
            primary_label: "Visit site",
            secondary_url: None,
            secondary_label: None,
        },
        ProjectItem {
            id: "proj-32",
            title: "Ngazement",
            image: "image/ngazement.png",
            description_html: "<b>Website Description</b>: A website providing information about an All-In-One, Customizable App Platform to engage with your community. I created several pages and added content to the site.",
            status: "Done",
            timeline: "Less than a month",
            badge: BuilderBadge::WordPressElementor,
            primary_url: "https://www.ngazement.com.au/",
            primary_label: "Visit site",
            secondary_url: None,
            secondary_label: None,
        },
        ProjectItem {
            id: "proj-33",
            title: "Paradises",
            image: "image/paradises.png",
            description_html: "<b>Website Description</b>: A website offering a comprehensive guide to all things travel – from avoiding pitfalls to advice and valuable cultural insights about your desired destination. I added numerous content pieces and made edits to various parts of the page. Additionally, I designed and created the proposal page, which they used as an email template.",
            status: "Finished",
            timeline: "Less than a month",
            badge: BuilderBadge::WordPressOnly,
            primary_url: "https://www.paradises.com/",
            primary_label: "Visit site",
            secondary_url: Some("https://paradises.com/emag/proposal/"),
            secondary_label: Some("Proposal Page"),
        },
        ProjectItem {
            id: "proj-34",
            title: "Rise Learning",
            image: "image/riselearning.png",
            description_html: "<b>Website Description</b>: A website for Rise Learning Academy, featuring programs, registrations, and other information. I created several pages and added content to the site.",
            status: "Finished",
            timeline: "Less than three days",
            badge: BuilderBadge::WordPressWPBakery,
            primary_url: "https://riselearning.com.au/",
            primary_label: "Visit site",
            secondary_url: None,
            secondary_label: None,
        },
        ProjectItem {
            id: "proj-35",
            title: "TCWA",
            image: "image/tcwa.png",
            description_html: "<b>Website Description</b>: A website for truck dealers based in Western Australia. I created and edited several pages, and added content to the site.",
            status: "Finished",
            timeline: "Less than a week",
            badge: BuilderBadge::WordPressElementor,
            primary_url: "https://tcwa.com.au/",
            primary_label: "Visit site",
            secondary_url: None,
            secondary_label: None,
        },
    ]
}

#[component]
fn SocialLinks() -> impl IntoView {
    view! {
        <div class="flex-space-between">
            <a href="mailto:mdfkprods@gmail.com" target="_blank" rel="noopener noreferrer" class="fa" aria-label="Email">
                <i class="fa-regular fa-envelope"></i>
            </a>
            <a href="https://wa.me/62895344880443" target="_blank" rel="noopener noreferrer" class="fa" aria-label="WhatsApp">
                <i class="fa-brands fa-whatsapp"></i>
            </a>
            <a href="https://www.upwork.com/freelancers/~0153f049580d192fd0?mp_source=share" target="_blank" rel="noopener noreferrer" class="fa" aria-label="Upwork">
                <i class="fa-brands fa-upwork"></i>
            </a>
            <a href="https://id.linkedin.com/in/muhammad-dwiky-fajar-kasih-23749a1a0" target="_blank" rel="noopener noreferrer" class="fa" aria-label="LinkedIn">
                <i class="fa-brands fa-linkedin-in"></i>
            </a>
        </div>
    }
}

#[component]
fn BuilderIcons(badge: BuilderBadge) -> impl IntoView {
    match badge {
        BuilderBadge::Shopify => view! {
            <div class="project-icon flex align-center">
                <i class="fa-brands fa-shopify" title="Shopify"></i>
            </div>
        }.into_view(),
        BuilderBadge::WordPressElementor => view! {
            <div class="project-icon flex align-center">
                <i class="fa-brands fa-wordpress-simple" title="Wordpress"></i>
                <i class="fa-brands fa-elementor" title="Elementor"></i>
            </div>
        }.into_view(),
        BuilderBadge::WordPressOxygen => view! {
            <div class="project-icon flex align-center">
                <i class="fa-brands fa-wordpress-simple" title="Wordpress"></i>
                <img src="image/oxygen.svg" width="22" title="Oxygen Builder" alt="Oxygen Builder" />
            </div>
        }.into_view(),
        BuilderBadge::WordPressWPBakery => view! {
            <div class="project-icon flex align-center">
                <i class="fa-brands fa-wordpress-simple" title="Wordpress"></i>
                <img src="image/wpbakery.svg" width="22" title="WPBakery" alt="WPBakery" />
            </div>
        }.into_view(),
        BuilderBadge::WordPressOnly => view! {
            <div class="project-icon flex align-center">
                <i class="fa-brands fa-wordpress-simple" title="Wordpress"></i>
            </div>
        }.into_view(),
    }
}

fn scroll_element_smooth(el: &Element) {
    let opts = ScrollIntoViewOptions::new();
    opts.set_behavior(web_sys::ScrollBehavior::Smooth);
    opts.set_block(ScrollLogicalPosition::Start);
    opts.set_inline(ScrollLogicalPosition::Nearest);
    el.scroll_into_view_with_scroll_into_view_options(&opts);
}

#[component]
fn App() -> impl IntoView {
    let projects = projects_data();
    let (content_shown, set_content_shown) = create_signal(false);
    let (content_active, set_content_active) = create_signal(false);
    let (hovered_project, set_hovered_project) = create_signal(Option::<&'static str>::None);

    let on_cmp_click = move |_| {
        set_content_shown.set(true);
        spawn_local(async move {
            gloo_timers::future::TimeoutFuture::new(10).await;
            set_content_active.set(true);
            if let Some(win) = web_sys::window() {
                if let Some(doc) = win.document() {
                    if let Some(goeshere) = doc.get_element_by_id("goeshere") {
                        scroll_element_smooth(&goeshere);
                    }
                }
            }
        });
    };

    let is_desktop = || {
        web_sys::window()
            .and_then(|w| w.inner_width().ok())
            .and_then(|v| v.as_f64())
            .map(|width| width > 768.0)
            .unwrap_or(false)
    };

    view! {
        <>
        <section id="header">
            <div class="flex-space-between container header-menu">
                <div class="logo">
                    <h2 class="logo1" style="font-size: 2.2rem; line-height: 0.6;">"MDFK"</h2>
                    <h2 class="logo2" style="letter-spacing: 5.3px; font-size: 1.7rem; color: #b3b3b3;">"prods"</h2>
                </div>
                <SocialLinks />
            </div>
        </section>

        <section id="intro" class="flex jus-center align-center">
            <div class="container flex align-center flex-column jus-center" id="intro-container">
                <h1 class="hello">"Hello, my name is"</h1>
                <div class="typewriter">
                    <h1 class="myname">
                        "Muhammad "
                        <span style="font-family: Handjet, sans-serif;">"Dwiky"</span>
                        " Fajar "
                        <span style="font-family: Handjet, sans-serif;">"Kasih"</span>
                    </h1>
                </div>
                <h3 class="myexp">"I'm a wordpress developer & front-end web developer with 4+ years of experience"</h3>
            </div>
            <div class="checkmyproject" id="cmp" on:click=on_cmp_click>
                <div style="font-family: Handjet, sans-serif; font-size: 18px; font-weight: 600; color: #494949; text-align: center; cursor: pointer;">
                    <span class="checkmyproject-text">"Click to see my projects! "</span>
                    <span><i class="fa-solid fa-chevron-down"></i></span>
                </div>
            </div>
        </section>

        <section
            id="content"
            class:show=move || content_shown.get()
            class:active=move || content_active.get()
        >
            <div id="goeshere"></div>
            <div id="goup">
                <a href="#header" aria-label="Go to top">
                    <i class="fa-solid fa-caret-up"></i>
                </a>
            </div>
            <div class="block border-top">
                <div class="block container-block">
                    <h4 style="font-size: 14px; font-style: italic; text-align: center; font-weight: 400; color: #8b8b8b; margin-bottom: 100px;">
                        "Status Note: " <br/>
                        <b>"Finished"</b> " – The website has been completed, with occasional ongoing management." <br/>
                        <b>"Done"</b> " – The website has been completed and is no longer being managed." <br/>
                        <b>"Still Managing"</b> " – The website has been completed and is currently under active management." <br/>
                        <b>"Website Manager"</b> " - Appointed officially as website manager (on contract/freelance)."
                    </h4>

                    {projects.into_iter().map(|p| {
                        let pid = p.id;
                        let is_hovered = move || hovered_project.get() == Some(pid);
                        view! {
                            <div
                                id=pid
                                class="project-item flex jus-sb align-stretch"
                                on:mouseover=move |_| {
                                    if is_desktop() {
                                        set_hovered_project.set(Some(pid));
                                    }
                                }
                                on:mouseout=move |_| {
                                    if is_desktop() {
                                        set_hovered_project.set(None);
                                    }
                                }
                            >
                                <div class="project-image">
                                    <img
                                        src=p.image
                                        alt=p.title
                                        class="project-img"
                                        class:show=is_hovered
                                    />
                                </div>
                                <div class="project-content">
                                    <h3 class="project-title">{p.title}</h3>
                                    <div class="project-description">
                                        <ul>
                                            <li inner_html=p.description_html></li>
                                            <li><b>"Status"</b> ": " {p.status}</li>
                                            <li><b>"Project Timeline"</b> ": " {p.timeline}</li>
                                        </ul>
                                    </div>
                                    <BuilderIcons badge=p.badge />
                                    <div class="project-link">
                                        <a href=p.primary_url target="_blank" rel="noopener noreferrer" style="margin-right: 8px;">
                                            {p.primary_label}
                                        </a>
                                        {p.secondary_url.zip(p.secondary_label).map(|(url, label)| view! {
                                            <a href=url target="_blank" rel="noopener noreferrer">{label}</a>
                                        })}
                                    </div>
                                </div>
                            </div>
                        }
                    }).collect::<Vec<_>>()}
                </div>
            </div>

            <div class="container-block footer">
                <h2 style="text-align: center; color: #494949; margin-bottom: 16px;">"Interested in collaborating?"</h2>
                <div class="flex jus-center">
                    <SocialLinks />
                </div>
            </div>
        </section>
        </>
    }
}

fn main() {
    let win = web_sys::window().expect("no window");
    let doc = win.document().expect("no document");
    if let Some(el) = doc.document_element() {
        let _ = el.set_attribute("lang", "en");
    }
    let mount = doc.get_element_by_id("root").expect("no #root element");
    mount_to(mount.unchecked_into::<HtmlElement>(), || view! { <App /> });
}