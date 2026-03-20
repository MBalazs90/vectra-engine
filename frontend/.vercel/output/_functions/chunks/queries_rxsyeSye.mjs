const POSTS_QUERY = `
  query Posts(
    $status: PostStatus
    $categorySlug: String
    $tagSlug: String
    $limit: Int
    $offset: Int
  ) {
    posts(
      status: $status
      categorySlug: $categorySlug
      tagSlug: $tagSlug
      limit: $limit
      offset: $offset
    ) {
      nodes {
        id
        title
        slug
        excerpt
        status
        contentHtml
        author {
          displayName
        }
        category {
          name
          slug
        }
        tags {
          name
          slug
        }
        publishedAt
        createdAt
      }
      totalCount
      hasNextPage
    }
  }
`;
const POST_BY_SLUG_QUERY = `
  query Post($slug: String!) {
    post(slug: $slug) {
      id
      title
      slug
      contentMarkdown
      contentHtml
      excerpt
      status
      author {
        displayName
        username
      }
      category {
        name
        slug
      }
      tags {
        name
        slug
      }
      publishedAt
      createdAt
      updatedAt
      seoTitle
      metaDescription
      jsonLd
      ogImageAlt
    }
  }
`;
const CATEGORIES_QUERY = `
  query Categories {
    categories {
      id
      name
      slug
      description
    }
  }
`;
const TAGS_QUERY = `
  query Tags {
    tags {
      id
      name
      slug
    }
  }
`;

export { CATEGORIES_QUERY as C, POSTS_QUERY as P, TAGS_QUERY as T, POST_BY_SLUG_QUERY as a };
