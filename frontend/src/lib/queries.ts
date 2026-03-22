// Plain strings — not gql tagged templates — to avoid SSR bundling issues
// with graphql-request's gql tag calling .replace() on undefined.

export const POSTS_QUERY = `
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

export const POST_BY_SLUG_QUERY = `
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

export const CATEGORIES_QUERY = `
  query Categories {
    categories {
      id
      name
      slug
      description
    }
  }
`;

export const TAGS_QUERY = `
  query Tags {
    tags {
      id
      name
      slug
    }
  }
`;

export const ADMIN_DASHBOARD_QUERY = `
  query AdminDashboard($trafficDays: Int) {
    adminDashboard(trafficDays: $trafficDays) {
      counts {
        totalPosts
        publishedPosts
        draftPosts
        categories
        tags
      }
      recentDrafts {
        id
        title
        slug
        excerpt
        createdAt
        updatedAt
      }
      recentPublished {
        id
        title
        slug
        excerpt
        publishedAt
        updatedAt
      }
      traffic {
        totalViews
        uniqueVisitors
        avgReadTime
        topPagePath
        topPageViews
      }
      health {
        semanticSearchEnabled
        aiMetadataEnabled
        indexedPosts
        backendVersion
        deploymentVersion
        environment
      }
    }
  }
`;

export const CREATE_POST_MUTATION = `
  mutation CreatePost($input: CreatePostInput!) {
    createPost(input: $input) {
      id
      slug
    }
  }
`;

export const UPDATE_POST_MUTATION = `
  mutation UpdatePost($id: String!, $input: UpdatePostInput!) {
    updatePost(id: $id, input: $input) {
      id
      slug
    }
  }
`;

export const DELETE_POST_MUTATION = `
  mutation DeletePost($id: String!) {
    deletePost(id: $id)
  }
`;

export const PUBLISH_POST_MUTATION = `
  mutation PublishPost($id: String!) {
    publishPost(id: $id) {
      id
      status
    }
  }
`;

export const CREATE_CATEGORY_MUTATION = `
  mutation CreateCategory($input: CreateCategoryInput!) {
    createCategory(input: $input) {
      id
      name
      slug
    }
  }
`;

export const CREATE_TAG_MUTATION = `
  mutation CreateTag($input: CreateTagInput!) {
    createTag(input: $input) {
      id
      name
      slug
    }
  }
`;
